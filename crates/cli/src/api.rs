use std::time::Duration;

use anyhow::{Context, Result, bail};
use reqwest::{Client, Method, RequestBuilder, Response, StatusCode, Url};
use serde::{Deserialize, Serialize};
use zeroshare_protocol::{
    CompleteShare, CreateDropbox, CreateShare, CreatedDropbox, CreatedShare, Download, DropboxContents, DropboxDetails,
    ShareDetails, SignParts, SignedPart, Token, UploadedPart,
};

pub const MAX_ATTEMPTS: u32 = 6;

/// A zeroshare server's HTTP API.
#[derive(Debug, Clone)]
pub struct Api {
    client: Client,
    server: Url,
}

#[derive(Deserialize)]
struct ErrorBody {
    message: String,
}

impl Api {
    pub fn new(mut server: Url) -> Result<Self> {
        if !matches!(server.scheme(), "http" | "https") {
            bail!("the server's address must start with https:// or http://");
        }
        if !server.path().ends_with('/') {
            server.set_path(&format!("{}/", server.path()));
        }
        let client = Client::builder()
            .user_agent(concat!("zeroshare/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(Duration::from_secs(15))
            .read_timeout(Duration::from_secs(60))
            .build()?;

        Ok(Self { client, server })
    }

    pub fn server(&self) -> &Url {
        &self.server
    }

    /// The HTTP client, for requests that go straight to the bucket.
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Creates a share. This isn't retried, because a lost response would leave a second share.
    pub async fn create(&self, share: &CreateShare, upload_token: Option<&Token>) -> Result<CreatedShare> {
        let mut request = self.request(Method::POST, "shares")?.json(share);
        if let Some(token) = upload_token {
            request = request.bearer_auth(token.expose());
        }
        let response = request.send().await.context("could not reach the server")?;
        if response.status() == StatusCode::UNAUTHORIZED {
            bail!(
                "the server needs a valid token: create one on your account page, or ask for the upload token, and set ZEROSHARE_TOKEN"
            );
        }

        Ok(check(response).await?.json().await?)
    }

    pub async fn sign_part(&self, id: &str, owner: &Token, number: u32) -> Result<SignedPart> {
        let body = SignParts { numbers: vec![number] };
        let parts: Vec<SignedPart> = self
            .call(Method::POST, &format!("shares/{id}/parts"), owner, Some(&body))
            .await?
            .json()
            .await?;

        parts
            .into_iter()
            .find(|part| part.number == number)
            .with_context(|| format!("the server didn't sign part {number}"))
    }

    pub async fn complete(&self, id: &str, owner: &Token, parts: Vec<UploadedPart>) -> Result<()> {
        let body = CompleteShare { parts };
        self.call(Method::POST, &format!("shares/{id}/completion"), owner, Some(&body))
            .await?;

        Ok(())
    }

    pub async fn details(&self, id: &str, access: &Token) -> Result<ShareDetails> {
        Ok(self
            .call(Method::GET, &format!("shares/{id}"), access, None::<&()>)
            .await?
            .json()
            .await?)
    }

    /// Uses up one of the share's downloads. This isn't retried, so that it uses up only one.
    pub async fn download(&self, id: &str, access: &Token) -> Result<Download> {
        let request = self
            .request(Method::POST, &format!("shares/{id}/downloads"))?
            .bearer_auth(access.expose());
        let response = request.send().await.context("could not reach the server")?;

        Ok(check(response).await?.json().await?)
    }

    pub async fn delete(&self, id: &str, owner: &Token) -> Result<()> {
        self.call(Method::DELETE, &format!("shares/{id}"), owner, None::<&()>)
            .await?;

        Ok(())
    }

    /// Creates a dropbox. This isn't retried, because a lost response would leave a second one.
    pub async fn create_dropbox(
        &self,
        dropbox: &CreateDropbox,
        upload_token: Option<&Token>,
    ) -> Result<CreatedDropbox> {
        let mut request = self.request(Method::POST, "dropboxes")?.json(dropbox);
        if let Some(token) = upload_token {
            request = request.bearer_auth(token.expose());
        }
        let response = request.send().await.context("could not reach the server")?;
        if response.status() == StatusCode::UNAUTHORIZED {
            bail!(
                "the server needs a valid token: create one on your account page, or ask for the upload token, and set ZEROSHARE_TOKEN"
            );
        }

        Ok(check(response).await?.json().await?)
    }

    /// Returns what a sender needs to upload to a dropbox.
    pub async fn dropbox(&self, id: &str, upload: &Token) -> Result<DropboxDetails> {
        Ok(self
            .call(Method::GET, &format!("dropboxes/{id}"), upload, None::<&()>)
            .await?
            .json()
            .await?)
    }

    pub async fn dropbox_contents(&self, id: &str, owner: &Token) -> Result<DropboxContents> {
        Ok(self
            .call(Method::GET, &format!("dropboxes/{id}/uploads"), owner, None::<&()>)
            .await?
            .json()
            .await?)
    }

    pub async fn delete_dropbox(&self, id: &str, owner: &Token) -> Result<()> {
        self.call(Method::DELETE, &format!("dropboxes/{id}"), owner, None::<&()>)
            .await?;

        Ok(())
    }

    pub async fn delete_dropbox_upload(&self, id: &str, owner: &Token, upload: &str) -> Result<()> {
        let path = format!("dropboxes/{id}/uploads/{upload}");
        self.call(Method::DELETE, &path, owner, None::<&()>).await?;

        Ok(())
    }

    fn request(&self, method: Method, path: &str) -> Result<RequestBuilder> {
        let url = self.server.join(&format!("api/{path}"))?;

        Ok(self.client.request(method, url).header("accept", "application/json"))
    }

    /// Sends a request that's safe to repeat, retrying while the server is busy or unreachable.
    async fn call(&self, method: Method, path: &str, token: &Token, body: Option<&impl Serialize>) -> Result<Response> {
        let mut attempt = 1;
        loop {
            let mut request = self.request(method.clone(), path)?.bearer_auth(token.expose());
            if let Some(body) = body {
                request = request.json(body);
            }
            let result = request.send().await;
            let retryable = match &result {
                Ok(response) => is_transient(response.status()),
                Err(_) => true,
            };
            if !retryable || attempt == MAX_ATTEMPTS {
                return check(result.context("could not reach the server")?).await;
            }
            tokio::time::sleep(retry_delay(attempt, result.ok().as_ref())).await;
            attempt += 1;
        }
    }
}

pub fn is_transient(status: StatusCode) -> bool {
    status.is_server_error() || matches!(status, StatusCode::TOO_MANY_REQUESTS | StatusCode::REQUEST_TIMEOUT)
}

/// Waits as long as the server asked, up to a minute, or backs off exponentially.
pub fn retry_delay(attempt: u32, response: Option<&Response>) -> Duration {
    let requested = response
        .and_then(|response| response.headers().get("retry-after")?.to_str().ok()?.parse().ok())
        .map(|seconds: u64| seconds.min(60));

    requested.map_or_else(|| Duration::from_millis(250 << attempt.min(6)), Duration::from_secs)
}

async fn check(response: Response) -> Result<Response> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    if status == StatusCode::NOT_FOUND {
        bail!("it doesn't exist, has expired or run out of downloads, or the link or passphrase is wrong");
    }
    match response.json::<ErrorBody>().await {
        Ok(body) => bail!("the server answered {status}: {}", crate::printable(&body.message)),
        Err(_) => bail!("the server answered {status}"),
    }
}
