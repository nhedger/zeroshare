use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bytes::Bytes;
use indicatif::ProgressBar;
use tokio::sync::{Semaphore, mpsc};
use tokio::task::{self, JoinSet};
use zeroshare_crypto::{
    CHUNK_SIZE, ContentKey, DropboxPublicKey, Protection, ShareSecret, chunk_count, encrypted_size,
};
use zeroshare_protocol::{CreateShare, CreatedShare, ENCRYPTED_CHUNK_SIZE, MAX_MANIFEST_LENGTH, Token, UploadedPart};

use crate::api::{Api, MAX_ATTEMPTS, is_transient, retry_delay};
use crate::archive::Reader;
use crate::concurrency::Concurrency;
use crate::link::{DeleteLink, ShareLink};
use crate::progress_bar;

/// Long enough for the largest part on a slow connection.
const PART_TIMEOUT: Duration = Duration::from_secs(30 * 60);

#[derive(Debug)]
pub struct Options {
    pub expires: Duration,
    pub max_downloads: Option<u32>,
    pub passphrase: Option<String>,
    pub upload_token: Option<Token>,
    pub dropbox: Option<Dropbox>,
    pub title: Option<String>,
    /// Where to email the sender when the share is downloaded.
    pub email: Option<String>,
}

/// A dropbox to send to, whose key has been checked against its link.
#[derive(Debug)]
pub struct Dropbox {
    pub id: String,
    pub upload_token: Token,
    pub key: DropboxPublicKey,
    /// Whether the owner gets an email that files arrived.
    pub notifies: bool,
    /// The owner's title for the dropbox.
    pub title: Option<String>,
}

#[derive(Debug)]
pub struct Sent {
    pub link: ShareLink,
    pub delete_link: DeleteLink,
    pub expires_at: String,
    /// Whether the email address must be confirmed first, with the link the server sent it.
    pub email_pending: bool,
}

pub async fn send(api: &Api, paths: &[PathBuf], options: Options) -> Result<Sent> {
    let (manifest, reader) = Reader::open(paths)?;
    let plaintext_size = manifest.size()?;
    let size = encrypted_size(plaintext_size);

    let protection = match options.passphrase {
        Some(_) => Protection::LinkAndPassphrase,
        None => Protection::Link,
    };
    let secret = ShareSecret::generate(protection)?;
    let keys = secret.derive_keys(options.passphrase.as_deref())?;
    let sealed_manifest = STANDARD.encode(keys.seal_manifest(&serde_json::to_vec(&manifest)?)?);
    ensure!(
        sealed_manifest.len() <= MAX_MANIFEST_LENGTH,
        "there are too many files for one share; put them in an archive first"
    );

    let sealed_secret = match &options.dropbox {
        Some(dropbox) => Some(STANDARD.encode(dropbox.key.seal(&secret)?)),
        None => None,
    };
    let owner = Token::generate()?;
    let request = CreateShare {
        manifest: sealed_manifest,
        size,
        access_hash: Token::from(*keys.access_token()).hash(),
        owner_hash: owner.hash(),
        expires_in: options.expires.as_secs(),
        max_downloads: options.max_downloads,
        dropbox: options.dropbox.as_ref().map(|dropbox| dropbox.id.clone()),
        sealed_secret,
        title: options.title.clone(),
        email: options.email.clone(),
        locale: None,
    };
    let token = match &options.dropbox {
        Some(dropbox) => Some(&dropbox.upload_token),
        None => options.upload_token.as_ref(),
    };
    let share = api.create(&request, token).await?;

    let parts = Parts {
        reader,
        next_chunk: 0,
        chunks: chunk_count(plaintext_size),
        plaintext_size,
    };
    let sealer = Sealer {
        key: keys.content().clone(),
        chunks: parts.chunks,
    };
    let uploaded = tokio::select! {
        uploaded = upload(api, &share, &owner, parts, sealer, size) => uploaded,
        _ = tokio::signal::ctrl_c() => Err(anyhow::anyhow!("cancelled")),
    };
    if let Err(error) = uploaded {
        if let Err(cleanup) = api.delete(&share.id, &owner).await {
            eprintln!("Could not remove the unfinished upload, which the server will do itself: {cleanup:#}");
        }
        return Err(error);
    }

    Ok(Sent {
        link: ShareLink {
            server: api.server().clone(),
            id: share.id.clone(),
            secret,
        },
        delete_link: DeleteLink {
            server: api.server().clone(),
            id: share.id,
            owner,
        },
        expires_at: share.expires_at,
        email_pending: share.email_pending,
    })
}

/// Reads parts in order on one thread, and seals and uploads several at a time.
async fn upload(
    api: &Api,
    share: &CreatedShare,
    owner: &Token,
    mut parts: Parts,
    sealer: Sealer,
    size: u64,
) -> Result<()> {
    ensure!(
        share.part_size > 0 && share.part_size.is_multiple_of(ENCRYPTED_CHUNK_SIZE),
        "the server asked for an unsupported part size"
    );
    let chunks_per_part = share.part_size / ENCRYPTED_CHUNK_SIZE;

    let (sender, mut read) = mpsc::channel::<PlainPart>(1);
    let reading = task::spawn_blocking(move || -> Result<()> {
        while let Some(part) = parts.next_part(chunks_per_part)? {
            if sender.blocking_send(part).is_err() {
                break;
            }
        }
        Ok(())
    });
    let sealer = Arc::new(sealer);
    // More sealing at once than there are cores would only make each part slower.
    let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
    let sealing = Arc::new(Semaphore::new(cores));

    let progress = progress_bar(size);
    let mut uploads = JoinSet::new();
    let mut parts = Vec::new();
    let mut number = 0;
    let concurrency = Arc::new(Mutex::new(Concurrency::new(share.part_size, Instant::now())));
    while let Some(part) = read.recv().await {
        // The limit may have dropped by more than one.
        while uploads.len() >= concurrency.lock().expect("lock poisoned").limit()
            && let Some(uploaded) = uploads.join_next().await
        {
            parts.push(uploaded??);
        }
        number += 1;
        let (sealer, sealing, concurrency) = (Arc::clone(&sealer), Arc::clone(&sealing), Arc::clone(&concurrency));
        let (api, id, owner, progress) = (api.clone(), share.id.clone(), owner.clone(), progress.clone());
        uploads.spawn(async move {
            let sealed = {
                let _core = sealing.acquire_owned().await?;
                task::spawn_blocking(move || sealer.seal(&part)).await??
            };
            upload_part(&api, &id, &owner, number, sealed.into(), &progress, &concurrency).await
        });
    }
    reading.await??;
    while let Some(uploaded) = uploads.join_next().await {
        parts.push(uploaded??);
    }
    progress.finish_and_clear();

    parts.sort_by_key(|part| part.number);
    api.complete(&share.id, owner, parts).await
}

/// Uploads one sealed part, retrying with the same ciphertext so that no nonce is ever reused.
async fn upload_part(
    api: &Api,
    id: &str,
    owner: &Token,
    number: u32,
    part: Bytes,
    progress: &ProgressBar,
    concurrency: &Mutex<Concurrency>,
) -> Result<UploadedPart> {
    let mut attempt = 1;
    loop {
        let signed = api.sign_part(id, owner, number).await?;
        let result = api
            .client()
            .put(signed.url)
            .timeout(PART_TIMEOUT)
            .body(part.clone())
            .send()
            .await;
        match &result {
            Ok(response) if response.status().is_success() => {
                let etag = response
                    .headers()
                    .get("etag")
                    .context("the bucket returned no ETag")?
                    .to_str()?
                    .to_owned();
                progress.inc(part.len() as u64);
                concurrency
                    .lock()
                    .expect("lock poisoned")
                    .uploaded(part.len() as u64, Instant::now());
                return Ok(UploadedPart { number, etag });
            }
            Ok(response) if !is_transient(response.status()) => {
                bail!("the bucket refused part {number}: {}", response.status());
            }
            _ if attempt == MAX_ATTEMPTS => match result {
                Ok(response) => bail!("the bucket kept failing on part {number}: {}", response.status()),
                // The URL is a credential, so keep it out of the message.
                Err(error) => return Err(error.without_url()).context(format!("could not upload part {number}")),
            },
            _ => {
                concurrency.lock().expect("lock poisoned").struggled(Instant::now());
                tokio::time::sleep(retry_delay(attempt, result.as_ref().ok())).await;
            }
        }
        attempt += 1;
    }
}

/// Reads the files in order, a part at a time.
struct Parts {
    reader: Reader,
    next_chunk: u64,
    chunks: u64,
    plaintext_size: u64,
}

/// A part's plaintext, and the index of its first chunk.
struct PlainPart {
    first_chunk: u64,
    plaintext: Vec<u8>,
}

impl Parts {
    fn next_part(&mut self, chunks_per_part: u64) -> Result<Option<PlainPart>> {
        if self.next_chunk == self.chunks {
            return Ok(None);
        }
        let first_chunk = self.next_chunk;
        let count = chunks_per_part.min(self.chunks - first_chunk);
        let mut plaintext = Vec::new();
        self.reader
            .by_ref()
            .take(count * CHUNK_SIZE as u64)
            .read_to_end(&mut plaintext)?;
        self.next_chunk += count;
        let expected = (count * CHUNK_SIZE as u64).min(self.plaintext_size - first_chunk * CHUNK_SIZE as u64);
        ensure!(
            plaintext.len() as u64 == expected,
            "the files changed while they were being read"
        );
        // Reading past the end makes the reader check that the last file didn't grow.
        if self.next_chunk == self.chunks {
            ensure!(
                self.reader.read(&mut [0])? == 0,
                "the files changed while they were being read"
            );
        }

        Ok(Some(PlainPart { first_chunk, plaintext }))
    }
}

/// Seals parts, on any thread: each chunk's nonce is its index, which [`Parts`] hands out once.
struct Sealer {
    key: ContentKey,
    chunks: u64,
}

impl Sealer {
    fn seal(&self, part: &PlainPart) -> Result<Vec<u8>> {
        Ok(self.key.seal_part(part.first_chunk, self.chunks, &part.plaintext)?)
    }
}
