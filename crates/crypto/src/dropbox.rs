use std::fmt;
use std::str::FromStr;

use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{ChaCha20Poly1305, Nonce};
use hkdf::Hkdf;
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey, StaticSecret};
use zeroize::Zeroizing;

use crate::keys::expand;
use crate::secret::{SECRET_SIZE, decode_fragment, encode_fragment};
use crate::{CryptoError, Protection, ShareKeys, ShareSecret};

const SEAL_AAD: &[u8] = b"zeroshare/v1/dropbox-seal";

/// An ephemeral public key, then the encrypted share secret and its tag.
pub const SEALED_SECRET_SIZE: usize = 32 + SECRET_SIZE + 16;

/// The random secret in a dropbox owner's link, from which its private key is derived.
pub struct DropboxSecret {
    bytes: Zeroizing<[u8; SECRET_SIZE]>,
    protection: Protection,
}

impl DropboxSecret {
    /// Creates a new random secret for one dropbox.
    ///
    /// # Errors
    ///
    /// Fails when the operating system can't provide randomness.
    pub fn generate(protection: Protection) -> Result<Self, CryptoError> {
        let mut bytes = Zeroizing::new([0; SECRET_SIZE]);
        getrandom::fill(bytes.as_mut_slice()).map_err(|_| CryptoError::Random)?;

        Ok(Self { bytes, protection })
    }

    /// Returns whether opening the dropbox needs a passphrase.
    #[must_use]
    pub fn protection(&self) -> Protection {
        self.protection
    }

    /// Encodes the secret for a URL fragment. [`FromStr`] reverses it.
    #[must_use]
    pub fn to_fragment(&self) -> String {
        encode_fragment(&self.bytes, self.protection)
    }

    /// Derives the dropbox's keys. With a passphrase this deliberately takes a noticeable time.
    ///
    /// # Errors
    ///
    /// Fails when a passphrase is missing or unexpected, or can't be stretched.
    pub fn derive_keys(&self, passphrase: Option<&str>) -> Result<DropboxKeys, CryptoError> {
        let mut input = Zeroizing::new([0; SECRET_SIZE + 32]);
        input[..SECRET_SIZE].copy_from_slice(self.bytes.as_slice());
        let length = match (self.protection, passphrase) {
            (Protection::Link, None) => SECRET_SIZE,
            (Protection::LinkAndPassphrase, Some(passphrase)) => {
                let stretched = ShareKeys::stretch_passphrase(&self.bytes, passphrase)?;
                input[SECRET_SIZE..].copy_from_slice(stretched.as_slice());
                input.len()
            }
            (Protection::Link, Some(_)) => return Err(CryptoError::UnexpectedPassphrase),
            (Protection::LinkAndPassphrase, None) => return Err(CryptoError::PassphraseRequired),
        };
        let hkdf = Hkdf::<Sha256>::new(None, &input[..length]);
        let private = StaticSecret::from(*expand(&hkdf, b"zeroshare/v1/dropbox-private-key"));

        Ok(DropboxKeys {
            public: DropboxPublicKey(PublicKey::from(&private)),
            private,
            owner_token: expand(&hkdf, b"zeroshare/v1/dropbox-owner-token"),
        })
    }
}

impl FromStr for DropboxSecret {
    type Err = CryptoError;

    fn from_str(fragment: &str) -> Result<Self, Self::Err> {
        let (bytes, protection) = decode_fragment(fragment)?;

        Ok(Self { bytes, protection })
    }
}

impl fmt::Debug for DropboxSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DropboxSecret")
            .field("protection", &self.protection)
            .finish_non_exhaustive()
    }
}

/// A dropbox's key pair, and the token that lets its owner list and delete what it holds.
pub struct DropboxKeys {
    private: StaticSecret,
    public: DropboxPublicKey,
    owner_token: Zeroizing<[u8; 32]>,
}

impl DropboxKeys {
    /// Returns the key that uploads are sealed to.
    #[must_use]
    pub fn public_key(&self) -> &DropboxPublicKey {
        &self.public
    }

    /// Returns the token that proves to the server that its bearer owns the dropbox.
    #[must_use]
    pub fn owner_token(&self) -> &[u8; 32] {
        &self.owner_token
    }

    /// Recovers an upload's share secret from [`DropboxPublicKey::seal`].
    ///
    /// # Errors
    ///
    /// Fails when the sealed secret was altered or sealed to another dropbox.
    pub fn open(&self, sealed: &[u8]) -> Result<ShareSecret, CryptoError> {
        let (ephemeral, ciphertext) = sealed
            .split_first_chunk::<32>()
            .filter(|(_, ciphertext)| ciphertext.len() == SECRET_SIZE + 16)
            .ok_or(CryptoError::Decrypt)?;
        let ephemeral = PublicKey::from(*ephemeral);
        let shared = self.private.diffie_hellman(&ephemeral);
        if !shared.was_contributory() {
            return Err(CryptoError::Decrypt);
        }
        let cipher = seal_cipher(shared.as_bytes(), &ephemeral, &self.public.0);
        let payload = Payload {
            msg: ciphertext,
            aad: SEAL_AAD,
        };
        let opened = Zeroizing::new(
            cipher
                .decrypt(&Nonce::default(), payload)
                .map_err(|_| CryptoError::Decrypt)?,
        );
        let bytes: [u8; SECRET_SIZE] = opened.as_slice().try_into().map_err(|_| CryptoError::Decrypt)?;

        Ok(ShareSecret::from_bytes(bytes, Protection::Link))
    }
}

impl fmt::Debug for DropboxKeys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DropboxKeys")
            .field("public", &self.public)
            .finish_non_exhaustive()
    }
}

/// The key that senders seal each upload's share secret to.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DropboxPublicKey(PublicKey);

impl DropboxPublicKey {
    /// Returns the address that the dropbox's upload link carries, which identifies this key.
    #[must_use]
    pub fn address(&self) -> DropboxAddress {
        let digest = Sha256::new_with_prefix(b"zeroshare/v1/dropbox-address")
            .chain_update(self.0.as_bytes())
            .finalize();
        let mut bytes = [0; SECRET_SIZE];
        bytes.copy_from_slice(&digest[..SECRET_SIZE]);

        DropboxAddress(bytes)
    }

    #[must_use]
    pub fn to_bytes(&self) -> [u8; 32] {
        self.0.to_bytes()
    }

    /// Encrypts a share's secret so that only the dropbox's owner can recover it.
    ///
    /// # Errors
    ///
    /// Fails when the share needs a passphrase, which uploads to a dropbox don't use, or when
    /// the operating system can't provide randomness.
    pub fn seal(&self, secret: &ShareSecret) -> Result<Vec<u8>, CryptoError> {
        if secret.protection() != Protection::Link {
            return Err(CryptoError::UnexpectedPassphrase);
        }
        let mut random = Zeroizing::new([0; 32]);
        getrandom::fill(random.as_mut_slice()).map_err(|_| CryptoError::Random)?;
        let ephemeral = StaticSecret::from(*random);
        let ephemeral_public = PublicKey::from(&ephemeral);
        let shared = ephemeral.diffie_hellman(&self.0);
        if !shared.was_contributory() {
            return Err(CryptoError::Encrypt);
        }
        let cipher = seal_cipher(shared.as_bytes(), &ephemeral_public, &self.0);
        let payload = Payload {
            msg: secret.bytes(),
            aad: SEAL_AAD,
        };
        let ciphertext = cipher
            .encrypt(&Nonce::default(), payload)
            .map_err(|_| CryptoError::Encrypt)?;

        Ok([ephemeral_public.as_bytes().as_slice(), &ciphertext].concat())
    }
}

impl From<[u8; 32]> for DropboxPublicKey {
    fn from(bytes: [u8; 32]) -> Self {
        Self(PublicKey::from(bytes))
    }
}

impl fmt::Debug for DropboxPublicKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DropboxPublicKey({})", self.address())
    }
}

/// What a dropbox's upload link carries: a fingerprint of its public key.
///
/// Senders fetch the public key from the server, and check it against this, so that the server
/// can't substitute its own. It also derives the token that lets them upload.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct DropboxAddress([u8; SECRET_SIZE]);

impl DropboxAddress {
    /// Returns the token that lets a sender upload to the dropbox.
    #[must_use]
    pub fn upload_token(&self) -> [u8; 32] {
        *expand(&Hkdf::new(None, &self.0), b"zeroshare/v1/dropbox-upload-token")
    }

    /// Checks that a public key from the server is the dropbox's.
    ///
    /// # Errors
    ///
    /// Fails when the key belongs to something else.
    pub fn verify(&self, key: &DropboxPublicKey) -> Result<(), CryptoError> {
        if key.address() == *self {
            Ok(())
        } else {
            Err(CryptoError::WrongDropboxKey)
        }
    }

    /// Encodes the address for a URL fragment. [`FromStr`] reverses it.
    #[must_use]
    pub fn to_fragment(&self) -> String {
        encode_fragment(&self.0, Protection::Link)
    }
}

impl FromStr for DropboxAddress {
    type Err = CryptoError;

    fn from_str(fragment: &str) -> Result<Self, Self::Err> {
        match decode_fragment(fragment)? {
            (bytes, Protection::Link) => Ok(Self(*bytes)),
            (_, Protection::LinkAndPassphrase) => Err(CryptoError::MalformedSecret),
        }
    }
}

impl fmt::Display for DropboxAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_fragment())
    }
}

impl fmt::Debug for DropboxAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "DropboxAddress({self})")
    }
}

/// Each ephemeral key seals one secret, so the key is never reused and the nonce can be zero.
fn seal_cipher(shared: &[u8; 32], ephemeral: &PublicKey, recipient: &PublicKey) -> ChaCha20Poly1305 {
    let salt = [ephemeral.as_bytes().as_slice(), recipient.as_bytes()].concat();
    let key = expand(
        &Hkdf::<Sha256>::new(Some(&salt), shared),
        b"zeroshare/v1/dropbox-seal-key",
    );

    ChaCha20Poly1305::new(key.as_slice().into())
}
