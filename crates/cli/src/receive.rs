use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail, ensure};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use reqwest::StatusCode;
use reqwest::header::RANGE;
use tokio::task;
use zeroshare_crypto::{CHUNK_SIZE, ChunkPosition, ShareKeys, TAG_SIZE, chunk_count, encrypted_size};
use zeroshare_protocol::{Manifest, ShareDetails, Token};

use crate::api::{Api, MAX_ATTEMPTS, is_transient, retry_delay};
use crate::archive::Writer;
use crate::link::ShareLink;
use crate::progress_bar;

/// A downloaded share.
pub struct Received {
    /// The sender's title, which isn't encrypted.
    pub title: Option<String>,
    pub paths: Vec<PathBuf>,
}

/// Downloads a share into `output`.
pub async fn receive(link: &ShareLink, passphrase: Option<&str>, output: &Path) -> Result<Received> {
    let api = Api::new(link.server.clone())?;
    let (manifest, keys, details) = manifest(&api, link, passphrase).await?;
    let access = Token::from(*keys.access_token());
    let plaintext_size = manifest.size()?;

    // Anything that can fail locally should fail before this uses up a download.
    let writer = Writer::create(&manifest, output)?;
    let url = api.download(&link.id, &access).await?.url;
    let decryptor = Decryptor {
        keys,
        writer,
        buffer: Vec::with_capacity(CHUNK_SIZE + TAG_SIZE),
        next_chunk: 0,
        chunks: chunk_count(plaintext_size),
    };

    let paths = download(&api, &url, details.size, decryptor).await?;

    Ok(Received {
        title: details.title,
        paths,
    })
}

/// Fetches and checks a share's file list, and returns it with the share's keys and details.
pub async fn manifest(
    api: &Api,
    link: &ShareLink,
    passphrase: Option<&str>,
) -> Result<(Manifest, ShareKeys, ShareDetails)> {
    let keys = link.secret.derive_keys(passphrase)?;
    let details = api.details(&link.id, &Token::from(*keys.access_token())).await?;
    let manifest = keys.open_manifest(&STANDARD.decode(&details.manifest)?)?;
    let manifest: Manifest = serde_json::from_slice(&manifest).context("the share's manifest is invalid")?;
    manifest.validate()?;
    ensure!(
        encrypted_size(manifest.size()?) == details.size,
        "the stored content doesn't match the share's manifest"
    );

    Ok((manifest, keys, details))
}

/// Streams the content through the decryptor, resuming where it stopped when the connection drops.
async fn download(api: &Api, url: &str, size: u64, mut decryptor: Decryptor) -> Result<Vec<PathBuf>> {
    let progress = progress_bar(size);
    let mut received = 0;
    let mut attempt = 1;

    while received < size {
        let result = api
            .client()
            .get(url)
            .header(RANGE, format!("bytes={received}-"))
            .send()
            .await;
        let delay = retry_delay(attempt, result.as_ref().ok());
        let error = match result {
            Ok(mut response) if response.status().is_success() => {
                ensure!(
                    received == 0 || response.status() == StatusCode::PARTIAL_CONTENT,
                    "the bucket can't resume downloads"
                );
                loop {
                    match response.chunk().await {
                        Ok(Some(bytes)) => {
                            task::block_in_place(|| decryptor.push(&bytes))?;
                            received += bytes.len() as u64;
                            progress.set_position(received);
                            attempt = 1;
                        }
                        Ok(None) => break None,
                        Err(error) => break Some(error),
                    }
                }
            }
            Ok(response) if is_transient(response.status()) => None,
            Ok(response) => bail!("the bucket refused the download: {}", response.status()),
            Err(error) => Some(error),
        };
        if received < size {
            if attempt == MAX_ATTEMPTS {
                match error {
                    // The URL is a credential, so keep it out of the message.
                    Some(error) => return Err(error.without_url()).context("the download kept failing"),
                    None => bail!("the download kept ending early"),
                }
            }
            tokio::time::sleep(delay).await;
            attempt += 1;
        }
    }
    progress.finish_and_clear();

    decryptor.finish()
}

struct Decryptor {
    keys: ShareKeys,
    writer: Writer,
    buffer: Vec<u8>,
    next_chunk: u64,
    chunks: u64,
}

impl Decryptor {
    fn push(&mut self, mut bytes: &[u8]) -> Result<()> {
        while !bytes.is_empty() {
            let wanted = CHUNK_SIZE + TAG_SIZE - self.buffer.len();
            let (now, later) = bytes.split_at(wanted.min(bytes.len()));
            self.buffer.extend_from_slice(now);
            bytes = later;
            if self.buffer.len() == CHUNK_SIZE + TAG_SIZE {
                self.open_chunk()?;
            }
        }

        Ok(())
    }

    fn finish(mut self) -> Result<Vec<PathBuf>> {
        if !self.buffer.is_empty() {
            self.open_chunk()?;
        }
        ensure!(self.next_chunk == self.chunks, "the share ended early");

        self.writer.finish()
    }

    fn open_chunk(&mut self) -> Result<()> {
        let position = if self.next_chunk + 1 == self.chunks {
            ChunkPosition::Last
        } else {
            ChunkPosition::Middle
        };
        self.keys.open_chunk(self.next_chunk, position, &mut self.buffer)?;
        self.writer.write_all(&self.buffer)?;
        self.buffer.clear();
        self.next_chunk += 1;

        Ok(())
    }
}
