//! The HTTP API that zeroshare's server and clients share.

mod layout;
mod manifest;
mod token;

use serde::{Deserialize, Serialize};

pub use layout::{ENCRYPTED_CHUNK_SIZE, MAX_PARTS, part_count, part_length, part_size};
pub use manifest::{InvalidManifestError, Manifest, ManifestEntry};
pub use token::{MalformedTokenError, Token, TokenHash};

/// Most part URLs that one request may ask for.
pub const MAX_PARTS_PER_REQUEST: usize = 100;

/// Longest accepted manifest, in base64 characters.
pub const MAX_MANIFEST_LENGTH: usize = 1024 * 1024;

/// Bytes in a share secret sealed to a dropbox: an X25519 public key, a secret, and a tag.
pub const SEALED_SECRET_SIZE: usize = 32 + 16 + 16;

/// The body of `POST /api/shares`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateShare {
    /// The encrypted manifest, in standard base64.
    pub manifest: String,
    /// The encrypted content's exact size in bytes.
    pub size: u64,
    /// The hash of the token that recipients present.
    pub access_hash: TokenHash,
    /// The hash of the token that the sender presents to upload and delete.
    pub owner_hash: TokenHash,
    /// Seconds until the share expires.
    pub expires_in: u64,
    /// How many downloads to allow, or `None` for no limit.
    pub max_downloads: Option<u32>,
    /// The dropbox to upload to, whose upload token then authorizes the request instead.
    ///
    /// Its uploads last as long as it does, and have no download limit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropbox: Option<String>,
    /// For a dropbox, the share's secret sealed to its public key, in standard base64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed_secret: Option<String>,
    /// A title for the people with the link. It isn't encrypted: the server stores it as it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// The response to `POST /api/shares`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedShare {
    /// The share's public identifier.
    pub id: String,
    /// The size of every part but the last.
    pub part_size: u64,
    /// When the share expires, in RFC 3339 format.
    pub expires_at: String,
}

/// The body of `POST /api/shares/{id}/parts`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignParts {
    /// The parts to sign, counted from 1.
    pub numbers: Vec<u32>,
}

/// A presigned request that uploads one part straight to the bucket.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignedPart {
    /// The part's number, counted from 1.
    pub number: u32,
    /// The URL to `PUT` the part to.
    pub url: String,
}

/// The body of `POST /api/shares/{id}/completion`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompleteShare {
    /// Every uploaded part, in order.
    pub parts: Vec<UploadedPart>,
}

/// A part the bucket has accepted.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadedPart {
    /// The part's number, counted from 1.
    pub number: u32,
    /// The `ETag` the bucket answered with.
    pub etag: String,
}

/// The response to `GET /api/shares/{id}`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShareDetails {
    /// The encrypted manifest, in standard base64.
    pub manifest: String,
    /// The encrypted content's size in bytes.
    pub size: u64,
    /// When the share expires, in RFC 3339 format.
    pub expires_at: String,
    /// How many whole downloads are left, or `None` for no limit.
    pub downloads_left: Option<u32>,
    /// How many more encrypted bytes may be downloaded, or `None` for no limit. A limit of N
    /// downloads lets the content be downloaded N times over, whole or a range at a time.
    #[serde(default)]
    pub bytes_left: Option<u64>,
    /// The sender's title, which isn't encrypted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// The body of `POST /api/shares/{id}/downloads`, which may also be left out to download everything.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StartDownload {
    /// The encrypted bytes to download, or `None` for all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub range: Option<ByteRange>,
    /// Names one visit to the share, chosen by the client. What a visit has received in the last
    /// few hours isn't counted against the share's downloads again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visit: Option<String>,
}

/// Bytes `start..end` of the encrypted content.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ByteRange {
    pub start: u64,
    pub end: u64,
}

/// The response to `POST /api/shares/{id}/downloads`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Download {
    /// A temporary URL to `GET` the encrypted content from. For a range, it only accepts a
    /// `Range` header of exactly `bytes={start}-{end - 1}`.
    pub url: String,
    /// What's left after this download, as in [`ShareDetails::bytes_left`].
    #[serde(default)]
    pub bytes_left: Option<u64>,
}

/// The body of `POST /api/dropboxes`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateDropbox {
    /// The dropbox's X25519 public key, in unpadded URL-safe base64.
    pub public_key: String,
    /// The hash of the token that senders present to upload.
    pub upload_hash: TokenHash,
    /// The hash of the token that the owner presents to list, download, and delete.
    pub owner_hash: TokenHash,
    /// Seconds until the dropbox and everything in it expire.
    pub expires_in: u64,
    /// Where to send a note when something arrives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// A title for the people with the link. It isn't encrypted: the server stores it as it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// The response to `POST /api/dropboxes`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatedDropbox {
    /// The dropbox's public identifier.
    pub id: String,
    /// When the dropbox expires, in RFC 3339 format.
    pub expires_at: String,
}

/// The response to `GET /api/dropboxes/{id}`, for senders.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropboxDetails {
    /// The key to seal each upload's secret to, which senders check against their link.
    pub public_key: String,
    /// When the dropbox expires, in RFC 3339 format.
    pub expires_at: String,
    /// Whether the owner gets an email when files arrive, so senders can say they were told.
    #[serde(default)]
    pub notifies: bool,
    /// The owner's title, which isn't encrypted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// The response to `GET /api/dropboxes/{id}/uploads`, for the owner.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropboxContents {
    /// When the dropbox expires, in RFC 3339 format.
    pub expires_at: String,
    /// Whether the owner gets an email when something arrives.
    pub notifies: bool,
    /// The owner's title, which isn't encrypted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Finished uploads, oldest first.
    pub uploads: Vec<DropboxUpload>,
}

/// One finished upload to a dropbox, which is a share of its own.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropboxUpload {
    /// The share's identifier.
    pub id: String,
    /// The share's secret, sealed to the dropbox's public key, in standard base64.
    pub sealed_secret: String,
    /// The encrypted content's size in bytes.
    pub size: u64,
    /// When the upload started, in RFC 3339 format.
    pub created_at: String,
}

/// Starts signing in the command-line client, which someone then approves in a browser.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartCliLogin {
    /// The hash of the token the client will send once approved.
    pub token_hash: TokenHash,
    /// What the account page calls the token, such as the computer's name.
    pub name: String,
}

/// A sign-in waiting for approval.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliLogin {
    /// The code to check in the browser, such as `WDJB-MJHT`.
    pub code: String,
    /// The page that approves it, with the code filled in.
    pub url: String,
    /// In seconds.
    pub expires_in: u64,
    /// How many seconds to wait between checks.
    pub interval: u64,
}

/// The account that approved a sign-in.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CliAccount {
    pub email: String,
}
