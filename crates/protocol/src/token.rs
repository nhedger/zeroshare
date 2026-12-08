use std::fmt;
use std::str::FromStr;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

/// A 256-bit bearer token. The server only stores its [`TokenHash`].
#[derive(Clone)]
pub struct Token([u8; 32]);

impl Token {
    /// Creates a random token.
    ///
    /// # Errors
    ///
    /// Fails when the operating system can't provide randomness.
    pub fn generate() -> Result<Self, getrandom::Error> {
        let mut bytes = [0; 32];
        getrandom::fill(&mut bytes)?;

        Ok(Self(bytes))
    }

    /// Returns the hash that identifies this token without revealing it.
    #[must_use]
    pub fn hash(&self) -> TokenHash {
        TokenHash(Sha256::digest(self.0).into())
    }

    /// Encodes the token for an `Authorization` header or a link.
    #[must_use]
    pub fn expose(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.0)
    }
}

impl From<[u8; 32]> for Token {
    fn from(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

impl FromStr for Token {
    type Err = MalformedTokenError;

    fn from_str(encoded: &str) -> Result<Self, Self::Err> {
        decode(encoded).map(Self)
    }
}

impl fmt::Debug for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Token(..)")
    }
}

/// The SHA-256 hash of a [`Token`], written as unpadded URL-safe base64.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct TokenHash([u8; 32]);

impl TokenHash {
    /// Checks a token against this hash in constant time.
    #[must_use]
    pub fn matches(&self, token: &Token) -> bool {
        self.0.ct_eq(&token.hash().0).into()
    }
}

impl fmt::Display for TokenHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&URL_SAFE_NO_PAD.encode(self.0))
    }
}

impl FromStr for TokenHash {
    type Err = MalformedTokenError;

    fn from_str(encoded: &str) -> Result<Self, Self::Err> {
        decode(encoded).map(Self)
    }
}

impl TryFrom<String> for TokenHash {
    type Error = MalformedTokenError;

    fn try_from(encoded: String) -> Result<Self, Self::Error> {
        encoded.parse()
    }
}

impl From<TokenHash> for String {
    fn from(hash: TokenHash) -> Self {
        hash.to_string()
    }
}

/// A token or token hash that isn't 32 bytes of URL-safe base64.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("malformed token")]
pub struct MalformedTokenError;

fn decode(encoded: &str) -> Result<[u8; 32], MalformedTokenError> {
    URL_SAFE_NO_PAD
        .decode(encoded)
        .ok()
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or(MalformedTokenError)
}
