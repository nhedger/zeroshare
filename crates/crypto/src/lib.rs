//! End-to-end encryption for zeroshare: everything the server must never be able to undo.
//!
//! A share is encrypted with keys derived from the secret in its link. A dropbox has a key pair,
//! and each upload to it is a share whose secret is sealed to the dropbox's public key.
//!
//! See `docs/DESIGN.md` for the construction and its threat model.

mod dropbox;
mod keys;
mod secret;

pub use dropbox::{DropboxAddress, DropboxKeys, DropboxPublicKey, DropboxSecret, SEALED_SECRET_SIZE};
pub use keys::{ChunkPosition, ContentKey, ShareKeys};
pub use secret::{Protection, ShareSecret};

/// Plaintext bytes in every content chunk but the last.
pub const CHUNK_SIZE: usize = 1024 * 1024;

/// Bytes that encryption adds to each chunk.
pub const TAG_SIZE: usize = 16;

/// Returns how many chunks content has. Empty content still has one, to authenticate its end.
#[must_use]
pub fn chunk_count(plaintext_size: u64) -> u64 {
    plaintext_size.div_ceil(CHUNK_SIZE as u64).max(1)
}

/// Returns the size of content once it's encrypted.
#[must_use]
pub fn encrypted_size(plaintext_size: u64) -> u64 {
    plaintext_size.saturating_add(chunk_count(plaintext_size) * TAG_SIZE as u64)
}

/// A failure to create, parse, or use a share's keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum CryptoError {
    /// The link's fragment isn't a share secret.
    #[error("the link's key is malformed or incomplete")]
    MalformedSecret,
    /// The link was made by an incompatible version.
    #[error("the link uses unsupported format version {0}")]
    UnsupportedVersion(u8),
    /// The share needs a passphrase and none was given.
    #[error("this share needs a passphrase")]
    PassphraseRequired,
    /// A passphrase was given for a share that has none.
    #[error("this share has no passphrase")]
    UnexpectedPassphrase,
    /// The data was corrupted, truncated, reordered, or encrypted with another key.
    #[error("decryption failed: the data is corrupt or the key is wrong")]
    Decrypt,
    /// Encryption was refused, because the input is too large.
    #[error("encryption failed")]
    Encrypt,
    /// The operating system couldn't provide randomness.
    #[error("the system's random number generator failed")]
    Random,
    /// The server sent a dropbox key that the upload link doesn't match.
    #[error("the server sent the wrong key for this dropbox")]
    WrongDropboxKey,
    /// The passphrase couldn't be stretched, usually for lack of memory.
    #[error("the passphrase could not be processed")]
    PassphraseHash,
}
