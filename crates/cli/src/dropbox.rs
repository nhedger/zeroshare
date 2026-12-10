//! Dropboxes: links that anyone can send files to, and only their owner can open.

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use zeroshare_crypto::{DropboxKeys, DropboxPublicKey, DropboxSecret, Protection};
use zeroshare_protocol::{CreateDropbox, DropboxContents, Manifest, Token};

use crate::api::Api;
use crate::link::{DropboxLink, DropboxOwnerLink, ShareLink};
use crate::{receive, send};

#[derive(Debug)]
pub struct Options {
    pub expires: Duration,
    pub passphrase: Option<String>,
    pub email: Option<String>,
    pub upload_token: Option<Token>,
    pub title: Option<String>,
}

#[derive(Debug)]
pub struct Created {
    pub link: DropboxLink,
    pub owner_link: DropboxOwnerLink,
    pub expires_at: String,
    /// Whether the email address must be confirmed first, with the link the server sent it.
    pub email_pending: bool,
}

pub async fn create(api: &Api, options: Options) -> Result<Created> {
    let protection = match options.passphrase {
        Some(_) => Protection::LinkAndPassphrase,
        None => Protection::Link,
    };
    let secret = DropboxSecret::generate(protection)?;
    let keys = secret.derive_keys(options.passphrase.as_deref())?;
    let address = keys.public_key().address();
    let request = CreateDropbox {
        public_key: URL_SAFE_NO_PAD.encode(keys.public_key().to_bytes()),
        upload_hash: Token::from(address.upload_token()).hash(),
        owner_hash: Token::from(*keys.owner_token()).hash(),
        expires_in: options.expires.as_secs(),
        email: options.email,
        title: options.title,
    };
    let created = api.create_dropbox(&request, options.upload_token.as_ref()).await?;

    Ok(Created {
        link: DropboxLink {
            server: api.server().clone(),
            id: created.id.clone(),
            address,
        },
        owner_link: DropboxOwnerLink {
            server: api.server().clone(),
            id: created.id,
            secret,
        },
        expires_at: created.expires_at,
        email_pending: created.email_pending,
    })
}

/// Fetches a dropbox's public key, and checks that it's the one its link names.
pub async fn recipient(api: &Api, link: &DropboxLink) -> Result<send::Dropbox> {
    let upload_token = Token::from(link.address.upload_token());
    let details = api.dropbox(&link.id, &upload_token).await?;
    let key: [u8; 32] = URL_SAFE_NO_PAD
        .decode(&details.public_key)
        .ok()
        .and_then(|bytes| bytes.try_into().ok())
        .context("the server sent a malformed dropbox key")?;
    let key = DropboxPublicKey::from(key);
    link.address.verify(&key)?;

    Ok(send::Dropbox {
        id: link.id.clone(),
        upload_token,
        key,
        notifies: details.notifies,
        title: details.title,
    })
}

/// An upload in a dropbox, with its share link and decrypted file list.
#[derive(Debug)]
pub struct Upload {
    pub link: ShareLink,
    pub manifest: Manifest,
    pub created_at: String,
}

/// A dropbox's owner's view of it.
#[derive(Debug)]
pub struct Opened {
    pub contents: DropboxContents,
    pub uploads: Vec<Upload>,
}

pub async fn open(link: &DropboxOwnerLink, passphrase: Option<&str>) -> Result<Opened> {
    let api = Api::new(link.server.clone())?;
    let keys = link.secret.derive_keys(passphrase)?;
    let contents = api.dropbox_contents(&link.id, &owner_token(&keys)).await?;

    let mut uploads = Vec::with_capacity(contents.uploads.len());
    for upload in &contents.uploads {
        let sealed = STANDARD.decode(&upload.sealed_secret)?;
        let secret = keys
            .open(&sealed)
            .with_context(|| format!("could not open upload {}", upload.id))?;
        let share = ShareLink {
            server: link.server.clone(),
            id: upload.id.clone(),
            secret,
        };
        let (manifest, ..) = receive::manifest(&api, &share, None).await?;
        uploads.push(Upload {
            link: share,
            manifest,
            created_at: upload.created_at.clone(),
        });
    }

    Ok(Opened { contents, uploads })
}

/// Downloads uploads into a folder each, named after the upload, and returns the paths it saved.
pub async fn download(uploads: &[Upload], output: &Path) -> Result<Vec<PathBuf>> {
    let mut saved = Vec::new();
    for upload in uploads {
        let folder = output.join(&upload.link.id);
        std::fs::create_dir_all(&folder).with_context(|| format!("could not create {}", folder.display()))?;
        saved.extend(receive::receive(&upload.link, None, &folder).await?.paths);
    }

    Ok(saved)
}

pub async fn delete(link: &DropboxOwnerLink, passphrase: Option<&str>, upload: Option<&str>) -> Result<()> {
    let api = Api::new(link.server.clone())?;
    let owner = owner_token(&link.secret.derive_keys(passphrase)?);
    match upload {
        Some(upload) => api.delete_dropbox_upload(&link.id, &owner, upload).await,
        None => api.delete_dropbox(&link.id, &owner).await,
    }
}

fn owner_token(keys: &DropboxKeys) -> Token {
    Token::from(*keys.owner_token())
}
