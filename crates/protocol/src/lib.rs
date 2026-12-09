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
    /// How many downloads are left, or `None` for no limit.
    pub downloads_left: Option<u32>,
}

/// The response to `POST /api/shares/{id}/downloads`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Download {
    /// A temporary URL to `GET` the encrypted content from.
    pub url: String,
}
