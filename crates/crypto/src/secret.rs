use std::fmt;
use std::str::FromStr;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use zeroize::Zeroizing;

use crate::{CryptoError, ShareKeys};

/// The link format's version, from 0 to 7.
const VERSION: u8 = 1;

/// 128 bits, which can't be guessed, and keep links short.
pub(crate) const SECRET_SIZE: usize = 16;

/// The characters in a fragment, at 6 bits each: the secret, and 4 bits for the version and protection.
const FRAGMENT_LENGTH: usize = 22;

/// Whether a share needs a passphrase on top of its link.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Protection {
    /// Anyone with the link can decrypt the share.
    Link,
    /// Decrypting takes both the link and a passphrase.
    LinkAndPassphrase,
}

/// The random secret that a share link carries in its URL fragment.
///
/// Browsers and HTTP clients never send fragments, so the server doesn't see it.
pub struct ShareSecret {
    bytes: Zeroizing<[u8; SECRET_SIZE]>,
    protection: Protection,
}

impl ShareSecret {
    /// Creates a new random secret. Use each one for a single share.
    ///
    /// # Errors
    ///
    /// Fails when the operating system can't provide randomness.
    pub fn generate(protection: Protection) -> Result<Self, CryptoError> {
        let mut bytes = Zeroizing::new([0; SECRET_SIZE]);
        getrandom::fill(bytes.as_mut_slice()).map_err(|_| CryptoError::Random)?;

        Ok(Self { bytes, protection })
    }

    /// Returns whether the share needs a passphrase.
    #[must_use]
    pub fn protection(&self) -> Protection {
        self.protection
    }

    /// Encodes the secret for a URL fragment. [`FromStr`] reverses it.
    #[must_use]
    pub fn to_fragment(&self) -> String {
        encode_fragment(&self.bytes, self.protection)
    }

    pub(crate) fn from_bytes(bytes: [u8; SECRET_SIZE], protection: Protection) -> Self {
        Self {
            bytes: Zeroizing::new(bytes),
            protection,
        }
    }

    pub(crate) fn bytes(&self) -> &[u8; SECRET_SIZE] {
        &self.bytes
    }

    /// Derives the share's keys. With a passphrase this deliberately takes a noticeable time.
    ///
    /// # Errors
    ///
    /// Fails when a passphrase is missing or unexpected, or can't be stretched.
    pub fn derive_keys(&self, passphrase: Option<&str>) -> Result<ShareKeys, CryptoError> {
        match (self.protection, passphrase) {
            (Protection::Link, None) => Ok(ShareKeys::derive(&self.bytes, None)),
            (Protection::LinkAndPassphrase, Some(passphrase)) => {
                let stretched = ShareKeys::stretch_passphrase(&self.bytes, passphrase)?;
                Ok(ShareKeys::derive(&self.bytes, Some(&stretched)))
            }
            (Protection::Link, Some(_)) => Err(CryptoError::UnexpectedPassphrase),
            (Protection::LinkAndPassphrase, None) => Err(CryptoError::PassphraseRequired),
        }
    }
}

impl FromStr for ShareSecret {
    type Err = CryptoError;

    fn from_str(fragment: &str) -> Result<Self, Self::Err> {
        let (bytes, protection) = decode_fragment(fragment)?;

        Ok(Self { bytes, protection })
    }
}

/// Encodes 16 bytes, the format's version, and a protection for a URL fragment.
pub(crate) fn encode_fragment(bytes: &[u8; SECRET_SIZE], protection: Protection) -> String {
    let protection = match protection {
        Protection::Link => 0,
        Protection::LinkAndPassphrase => 1,
    };
    let mut encoded = Zeroizing::new([0; SECRET_SIZE + 1]);
    encoded[..SECRET_SIZE].copy_from_slice(bytes);
    encoded[SECRET_SIZE] = (VERSION << 1 | protection) << 4;

    let mut fragment = URL_SAFE_NO_PAD.encode(encoded.as_slice());
    // The last byte's low bits are zero, so the character after these is always `A`.
    fragment.truncate(FRAGMENT_LENGTH);

    fragment
}

/// Reverses [`encode_fragment`].
pub(crate) fn decode_fragment(fragment: &str) -> Result<(Zeroizing<[u8; SECRET_SIZE]>, Protection), CryptoError> {
    if fragment.len() != FRAGMENT_LENGTH {
        return Err(CryptoError::MalformedSecret);
    }
    let padded = Zeroizing::new(format!("{fragment}A"));
    let decoded = URL_SAFE_NO_PAD
        .decode(padded.as_bytes())
        .map(Zeroizing::new)
        .map_err(|_| CryptoError::MalformedSecret)?;
    let (bytes, &[settings]) = decoded
        .split_first_chunk::<SECRET_SIZE>()
        .ok_or(CryptoError::MalformedSecret)?
    else {
        return Err(CryptoError::MalformedSecret);
    };

    let version = settings >> 5;
    if version != VERSION {
        return Err(CryptoError::UnsupportedVersion(version));
    }
    let protection = if settings >> 4 & 1 == 0 {
        Protection::Link
    } else {
        Protection::LinkAndPassphrase
    };

    Ok((Zeroizing::new(*bytes), protection))
}

impl fmt::Debug for ShareSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShareSecret")
            .field("protection", &self.protection)
            .finish_non_exhaustive()
    }
}
