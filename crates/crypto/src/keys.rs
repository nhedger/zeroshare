use std::fmt;

use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, AeadInPlace, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Nonce, XChaCha20Poly1305, XNonce};
use hkdf::Hkdf;
use sha2::Sha256;
use zeroize::Zeroizing;

use crate::secret::SECRET_SIZE;
use crate::{CHUNK_SIZE, CryptoError, TAG_SIZE};

const MANIFEST_NONCE_SIZE: usize = 24;
const MANIFEST_AAD: &[u8] = b"zeroshare/v1/manifest";
const CONTENT_AAD: &[u8] = b"zeroshare/v1/content";

/// Argon2id cost: RFC 9106's second recommended option, 64 MiB and 3 passes over 4 lanes.
/// Changing it makes existing passphrase-protected links undecryptable.
const ARGON2_MEMORY_KIB: u32 = 64 * 1024;
const ARGON2_PASSES: u32 = 3;
const ARGON2_LANES: u32 = 4;

/// Whether a chunk ends the content, which is how truncation is detected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChunkPosition {
    /// More chunks follow.
    Middle,
    /// This is the final chunk.
    Last,
}

/// The keys of one share, derived from its secret and optional passphrase.
pub struct ShareKeys {
    content: ContentKey,
    manifest: XChaCha20Poly1305,
    access_token: Zeroizing<[u8; 32]>,
}

impl ShareKeys {
    pub(crate) fn derive(secret: &[u8; SECRET_SIZE], stretched_passphrase: Option<&[u8; 32]>) -> Self {
        let mut input = Zeroizing::new([0; SECRET_SIZE + 32]);
        input[..SECRET_SIZE].copy_from_slice(secret);
        let length = match stretched_passphrase {
            Some(stretched) => {
                input[SECRET_SIZE..].copy_from_slice(stretched);
                input.len()
            }
            None => SECRET_SIZE,
        };
        let hkdf = Hkdf::<Sha256>::new(None, &input[..length]);

        Self {
            content: ContentKey::from_bytes(*expand(&hkdf, b"zeroshare/v1/content-key")),
            manifest: XChaCha20Poly1305::new(expand(&hkdf, b"zeroshare/v1/manifest-key").as_slice().into()),
            access_token: expand(&hkdf, b"zeroshare/v1/access-token"),
        }
    }

    /// Stretches a passphrase, salted by the share's own secret so that the salt is unique to it.
    pub(crate) fn stretch_passphrase(
        secret: &[u8; SECRET_SIZE],
        passphrase: &str,
    ) -> Result<Zeroizing<[u8; 32]>, CryptoError> {
        let salt = expand(&Hkdf::new(None, secret), b"zeroshare/v1/passphrase-salt");
        let params = Params::new(ARGON2_MEMORY_KIB, ARGON2_PASSES, ARGON2_LANES, Some(32))
            .map_err(|_| CryptoError::PassphraseHash)?;
        let mut stretched = Zeroizing::new([0; 32]);
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params)
            .hash_password_into(passphrase.as_bytes(), salt.as_slice(), stretched.as_mut_slice())
            .map_err(|_| CryptoError::PassphraseHash)?;

        Ok(stretched)
    }

    /// Returns the token that proves to the server that its bearer can decrypt the share.
    ///
    /// The server learns nothing about the encryption keys from it.
    #[must_use]
    pub fn access_token(&self) -> &[u8; 32] {
        &self.access_token
    }

    /// Encrypts the manifest, which lists the share's file names and sizes.
    ///
    /// # Errors
    ///
    /// Fails when the operating system can't provide randomness.
    pub fn seal_manifest(&self, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let mut nonce = [0; MANIFEST_NONCE_SIZE];
        getrandom::fill(&mut nonce).map_err(|_| CryptoError::Random)?;
        let payload = Payload {
            msg: plaintext,
            aad: MANIFEST_AAD,
        };
        let ciphertext = self
            .manifest
            .encrypt(XNonce::from_slice(&nonce), payload)
            .map_err(|_| CryptoError::Encrypt)?;

        Ok([nonce.as_slice(), &ciphertext].concat())
    }

    /// Decrypts a manifest from [`seal_manifest`](Self::seal_manifest).
    ///
    /// # Errors
    ///
    /// Fails when the manifest was altered or belongs to another share.
    pub fn open_manifest(&self, sealed: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let (nonce, ciphertext) = sealed
            .split_at_checked(MANIFEST_NONCE_SIZE)
            .ok_or(CryptoError::Decrypt)?;
        let payload = Payload {
            msg: ciphertext,
            aad: MANIFEST_AAD,
        };

        self.manifest
            .decrypt(XNonce::from_slice(nonce), payload)
            .map_err(|_| CryptoError::Decrypt)
    }

    /// The key that encrypts the content, for sealing or opening chunks on several threads.
    #[must_use]
    pub fn content(&self) -> &ContentKey {
        &self.content
    }

    /// Encrypts one content chunk in place, appending its tag. See [`ContentKey::seal_chunk`].
    ///
    /// # Errors
    ///
    /// Fails when the chunk is too large for the cipher.
    pub fn seal_chunk(&self, index: u64, position: ChunkPosition, chunk: &mut Vec<u8>) -> Result<(), CryptoError> {
        self.content.seal_chunk(index, position, chunk)
    }

    /// Decrypts one content chunk in place, removing its tag.
    ///
    /// # Errors
    ///
    /// Fails when the chunk was altered, or isn't the one at this index and position.
    pub fn open_chunk(&self, index: u64, position: ChunkPosition, chunk: &mut Vec<u8>) -> Result<(), CryptoError> {
        self.content.open_chunk(index, position, chunk)
    }
}

/// The key that encrypts a share's content. Every chunk stands alone, so threads can share it.
#[derive(Clone)]
pub struct ContentKey {
    cipher: ChaCha20Poly1305,
    bytes: Zeroizing<[u8; 32]>,
}

impl ContentKey {
    /// Rebuilds a key from [`to_bytes`](Self::to_bytes), such as in another worker.
    #[must_use]
    pub fn from_bytes(bytes: [u8; 32]) -> Self {
        let bytes = Zeroizing::new(bytes);

        Self {
            cipher: ChaCha20Poly1305::new(bytes.as_slice().into()),
            bytes,
        }
    }

    /// The raw key, to hand to another worker. Never let it leave the device.
    #[must_use]
    pub fn to_bytes(&self) -> Zeroizing<[u8; 32]> {
        self.bytes.clone()
    }

    /// Encrypts one content chunk in place, appending its tag.
    ///
    /// The nonce is the chunk's index, so never encrypt different data at the same index with
    /// the same key. Retry an upload with the ciphertext, not by reading the file again.
    ///
    /// # Errors
    ///
    /// Fails when the chunk is too large for the cipher.
    pub fn seal_chunk(&self, index: u64, position: ChunkPosition, chunk: &mut Vec<u8>) -> Result<(), CryptoError> {
        self.cipher
            .encrypt_in_place(&chunk_nonce(index, position), CONTENT_AAD, chunk)
            .map_err(|_| CryptoError::Encrypt)
    }

    /// Encrypts consecutive chunks starting at `first_chunk`, of content that has `chunk_count`
    /// chunks in all, so that the chunk at the end of the content is sealed as the last.
    ///
    /// Hand out each range of chunks once, wherever the parts are sealed: see [`seal_chunk`](Self::seal_chunk).
    ///
    /// # Errors
    ///
    /// Fails when a chunk is too large for the cipher.
    pub fn seal_part(&self, first_chunk: u64, chunk_count: u64, plaintext: &[u8]) -> Result<Vec<u8>, CryptoError> {
        let mut sealed = Vec::with_capacity(plaintext.len() + plaintext.len().div_ceil(CHUNK_SIZE).max(1) * TAG_SIZE);
        let mut chunk = Vec::with_capacity(CHUNK_SIZE + TAG_SIZE);
        // Empty content still has one, empty, last chunk.
        let pieces: Vec<&[u8]> = if plaintext.is_empty() {
            vec![&[]]
        } else {
            plaintext.chunks(CHUNK_SIZE).collect()
        };
        for (index, piece) in (first_chunk..).zip(pieces) {
            let position = if index + 1 == chunk_count {
                ChunkPosition::Last
            } else {
                ChunkPosition::Middle
            };
            chunk.clear();
            chunk.extend_from_slice(piece);
            self.seal_chunk(index, position, &mut chunk)?;
            sealed.extend_from_slice(&chunk);
        }

        Ok(sealed)
    }

    /// Decrypts one content chunk in place, removing its tag.
    ///
    /// # Errors
    ///
    /// Fails when the chunk was altered, or isn't the one at this index and position.
    pub fn open_chunk(&self, index: u64, position: ChunkPosition, chunk: &mut Vec<u8>) -> Result<(), CryptoError> {
        self.cipher
            .decrypt_in_place(&chunk_nonce(index, position), CONTENT_AAD, chunk)
            .map_err(|_| CryptoError::Decrypt)
    }
}

impl fmt::Debug for ContentKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ContentKey").finish_non_exhaustive()
    }
}

impl fmt::Debug for ShareKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShareKeys").finish_non_exhaustive()
    }
}

pub(crate) fn expand(hkdf: &Hkdf<Sha256>, info: &[u8]) -> Zeroizing<[u8; 32]> {
    let mut key = Zeroizing::new([0; 32]);
    hkdf.expand(info, key.as_mut_slice())
        .expect("32 bytes is a valid HKDF-SHA256 output length");

    key
}

fn chunk_nonce(index: u64, position: ChunkPosition) -> Nonce {
    let mut nonce = [0; 12];
    nonce[3] = match position {
        ChunkPosition::Middle => 0,
        ChunkPosition::Last => 1,
    };
    nonce[4..].copy_from_slice(&index.to_be_bytes());

    nonce.into()
}
