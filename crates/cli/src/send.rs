use std::io::Read;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use bytes::Bytes;
use indicatif::ProgressBar;
use tokio::sync::mpsc;
use tokio::task::{self, JoinSet};
use zeroshare_crypto::{
    CHUNK_SIZE, ChunkPosition, DropboxPublicKey, Protection, ShareKeys, ShareSecret, TAG_SIZE, chunk_count,
    encrypted_size,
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
    };
    let token = match &options.dropbox {
        Some(dropbox) => Some(&dropbox.upload_token),
        None => options.upload_token.as_ref(),
    };
    let share = api.create(&request, token).await?;

    let encryptor = Encryptor {
        reader,
        keys,
        next_chunk: 0,
        chunks: chunk_count(plaintext_size),
    };
    let uploaded = tokio::select! {
        uploaded = upload(api, &share, &owner, encryptor, size) => uploaded,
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
    })
}

async fn upload(api: &Api, share: &CreatedShare, owner: &Token, mut encryptor: Encryptor, size: u64) -> Result<()> {
    ensure!(
        share.part_size > 0 && share.part_size.is_multiple_of(ENCRYPTED_CHUNK_SIZE),
        "the server asked for an unsupported part size"
    );
    let chunks_per_part = share.part_size / ENCRYPTED_CHUNK_SIZE;

    let (sender, mut encrypted) = mpsc::channel::<Bytes>(1);
    let encrypting = task::spawn_blocking(move || -> Result<()> {
        while let Some(part) = encryptor.next_part(chunks_per_part)? {
            if sender.blocking_send(part.into()).is_err() {
                break;
            }
        }
        Ok(())
    });

    let progress = progress_bar(size);
    let mut uploads = JoinSet::new();
    let mut parts = Vec::new();
    let mut number = 0;
    let concurrency = Arc::new(Mutex::new(Concurrency::new(share.part_size, Instant::now())));
    while let Some(part) = encrypted.recv().await {
        // The limit may have dropped by more than one.
        while uploads.len() >= concurrency.lock().expect("lock poisoned").limit()
            && let Some(uploaded) = uploads.join_next().await
        {
            parts.push(uploaded??);
        }
        number += 1;
        uploads.spawn(upload_part(
            api.clone(),
            share.id.clone(),
            owner.clone(),
            number,
            part,
            progress.clone(),
            Arc::clone(&concurrency),
        ));
    }
    encrypting.await??;
    while let Some(uploaded) = uploads.join_next().await {
        parts.push(uploaded??);
    }
    progress.finish_and_clear();

    parts.sort_by_key(|part| part.number);
    api.complete(&share.id, owner, parts).await
}

/// Uploads one part, retrying with the same ciphertext so that no nonce is ever reused.
async fn upload_part(
    api: Api,
    id: String,
    owner: Token,
    number: u32,
    part: Bytes,
    progress: ProgressBar,
    concurrency: Arc<Mutex<Concurrency>>,
) -> Result<UploadedPart> {
    let mut attempt = 1;
    loop {
        let signed = api.sign_part(&id, &owner, number).await?;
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

struct Encryptor {
    reader: Reader,
    keys: ShareKeys,
    next_chunk: u64,
    chunks: u64,
}

impl Encryptor {
    fn next_part(&mut self, chunks_per_part: u64) -> Result<Option<Vec<u8>>> {
        if self.next_chunk == self.chunks {
            return Ok(None);
        }
        let mut part = Vec::new();
        for _ in 0..chunks_per_part.min(self.chunks - self.next_chunk) {
            let mut chunk = Vec::with_capacity(CHUNK_SIZE + TAG_SIZE);
            self.reader.by_ref().take(CHUNK_SIZE as u64).read_to_end(&mut chunk)?;
            let position = if self.next_chunk + 1 == self.chunks {
                // Reading past the end makes the reader check that the last file didn't grow.
                ensure!(
                    self.reader.read(&mut [0])? == 0,
                    "the files changed while they were being read"
                );
                ChunkPosition::Last
            } else {
                ChunkPosition::Middle
            };
            self.keys.seal_chunk(self.next_chunk, position, &mut chunk)?;
            part.extend_from_slice(&chunk);
            self.next_chunk += 1;
        }

        Ok(Some(part))
    }
}
