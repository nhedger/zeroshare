use std::fmt;
use std::str::FromStr;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use zeroize::Zeroizing;

use crate::{CryptoError, ShareKeys};

const VERSION: u8 = 1;
const SECRET_SIZE: usize = 32;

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
        let mut encoded = Zeroizing::new([0; SECRET_SIZE + 2]);
        encoded[0] = VERSION;
        encoded[1] = match self.protection {
            Protection::Link => 0,
            Protection::LinkAndPassphrase => 1,
        };
        encoded[2..].copy_from_slice(self.bytes.as_slice());

        URL_SAFE_NO_PAD.encode(encoded.as_slice())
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
        let decoded = URL_SAFE_NO_PAD
            .decode(fragment)
            .map(Zeroizing::new)
            .map_err(|_| CryptoError::MalformedSecret)?;
        let [version, protection, secret @ ..] = decoded.as_slice() else {
            return Err(CryptoError::MalformedSecret);
        };
        if *version != VERSION {
            return Err(CryptoError::UnsupportedVersion(*version));
        }
        let protection = match protection {
            0 => Protection::Link,
            1 => Protection::LinkAndPassphrase,
            _ => return Err(CryptoError::MalformedSecret),
        };
        if secret.len() != SECRET_SIZE {
            return Err(CryptoError::MalformedSecret);
        }
        let mut bytes = Zeroizing::new([0; SECRET_SIZE]);
        bytes.copy_from_slice(secret);

        Ok(Self { bytes, protection })
    }
}

impl fmt::Debug for ShareSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ShareSecret")
            .field("protection", &self.protection)
            .finish_non_exhaustive()
    }
}
