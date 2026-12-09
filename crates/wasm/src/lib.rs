//! zeroshare's encryption for browsers.
//!
//! [`Sealer`] and [`Opener`] number chunks themselves, so JavaScript can't reuse a nonce.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use wasm_bindgen::prelude::*;
use zeroshare_crypto::{
    CHUNK_SIZE, ChunkPosition, DropboxAddress, DropboxKeys, DropboxPublicKey, DropboxSecret, Protection, ShareKeys,
    ShareSecret, TAG_SIZE, chunk_count,
};
use zeroshare_protocol::{Manifest, Token};

/// Returns the size of content once it's encrypted.
#[wasm_bindgen(js_name = encryptedSize)]
pub fn encrypted_size(plaintext_size: u64) -> u64 {
    zeroshare_crypto::encrypted_size(plaintext_size)
}

/// Returns the plaintext size of every chunk but the last.
#[wasm_bindgen(js_name = chunkSize)]
pub fn chunk_size() -> usize {
    CHUNK_SIZE
}

/// Returns the encrypted size of every chunk but the last.
#[wasm_bindgen(js_name = encryptedChunkSize)]
pub fn encrypted_chunk_size() -> usize {
    CHUNK_SIZE + TAG_SIZE
}

/// Returns whether the share behind a link's fragment needs a passphrase.
#[wasm_bindgen(js_name = needsPassphrase)]
pub fn needs_passphrase(fragment: &str) -> Result<bool, JsError> {
    let secret: ShareSecret = fragment.parse()?;

    Ok(secret.protection() == Protection::LinkAndPassphrase)
}

/// The token that uploads and deletes a share.
#[wasm_bindgen]
pub struct OwnerToken(Token);

#[wasm_bindgen]
impl OwnerToken {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Result<OwnerToken, JsError> {
        Ok(Self(Token::generate()?))
    }

    pub fn token(&self) -> String {
        self.0.expose()
    }

    pub fn hash(&self) -> String {
        self.0.hash().to_string()
    }
}

/// Encrypts one new share.
#[wasm_bindgen]
pub struct Sealer {
    secret: ShareSecret,
    keys: ShareKeys,
    chunks: Chunks,
}

#[wasm_bindgen]
impl Sealer {
    /// Creates the keys of a share whose files have `plaintext_size` bytes together.
    #[wasm_bindgen(constructor)]
    pub fn new(plaintext_size: u64, passphrase: Option<String>) -> Result<Sealer, JsError> {
        let protection = match passphrase {
            Some(_) => Protection::LinkAndPassphrase,
            None => Protection::Link,
        };
        let secret = ShareSecret::generate(protection)?;
        let keys = secret.derive_keys(passphrase.as_deref())?;

        Ok(Self {
            secret,
            keys,
            chunks: Chunks::new(plaintext_size),
        })
    }

    pub fn fragment(&self) -> String {
        self.secret.to_fragment()
    }

    #[wasm_bindgen(js_name = accessHash)]
    pub fn access_hash(&self) -> String {
        Token::from(*self.keys.access_token()).hash().to_string()
    }

    /// Seals the share's secret to a dropbox's public key, and returns it in base64.
    #[wasm_bindgen(js_name = sealTo)]
    pub fn seal_to(&self, public_key: &str) -> Result<String, JsError> {
        Ok(STANDARD.encode(decode_public_key(public_key)?.seal(&self.secret)?))
    }

    /// Encrypts a JSON manifest, and returns it in base64.
    #[wasm_bindgen(js_name = sealManifest)]
    pub fn seal_manifest(&self, json: &str) -> Result<String, JsError> {
        let manifest: Manifest = serde_json::from_str(json)?;
        manifest.validate()?;

        Ok(STANDARD.encode(self.keys.seal_manifest(&serde_json::to_vec(&manifest)?)?))
    }

    /// Encrypts the next chunk.
    #[wasm_bindgen(js_name = sealChunk)]
    pub fn seal_chunk(&mut self, mut chunk: Vec<u8>) -> Result<Vec<u8>, JsError> {
        let (index, position, size) = self.chunks.next()?;
        if chunk.len() != size {
            return Err(JsError::new("the files changed while they were being read"));
        }
        self.keys.seal_chunk(index, position, &mut chunk)?;

        Ok(chunk)
    }
}

/// Decrypts one share.
#[wasm_bindgen]
pub struct Opener {
    keys: ShareKeys,
    chunks: Chunks,
}

#[wasm_bindgen]
impl Opener {
    #[wasm_bindgen(constructor)]
    pub fn new(fragment: &str, passphrase: Option<String>) -> Result<Opener, JsError> {
        let secret: ShareSecret = fragment.parse()?;

        Ok(Self {
            keys: secret.derive_keys(passphrase.as_deref())?,
            chunks: Chunks::default(),
        })
    }

    #[wasm_bindgen(js_name = accessToken)]
    pub fn access_token(&self) -> String {
        Token::from(*self.keys.access_token()).expose()
    }

    /// Decrypts and checks a base64 manifest, and returns it as JSON. Do this before any chunk.
    #[wasm_bindgen(js_name = openManifest)]
    pub fn open_manifest(&mut self, sealed: &str, encrypted_size: u64) -> Result<String, JsError> {
        let json = self.keys.open_manifest(&STANDARD.decode(sealed)?)?;
        let manifest: Manifest = serde_json::from_slice(&json)?;
        manifest.validate()?;
        let size = manifest.size()?;
        if zeroshare_crypto::encrypted_size(size) != encrypted_size {
            return Err(JsError::new("the stored content doesn't match the share's manifest"));
        }
        self.chunks = Chunks::new(size);

        Ok(serde_json::to_string(&manifest)?)
    }

    /// Decrypts the next chunk.
    #[wasm_bindgen(js_name = openChunk)]
    pub fn open_chunk(&mut self, mut chunk: Vec<u8>) -> Result<Vec<u8>, JsError> {
        let (index, position, _) = self.chunks.next()?;
        self.keys.open_chunk(index, position, &mut chunk)?;

        Ok(chunk)
    }

    /// Returns whether every chunk was decrypted. Content isn't complete until this is true.
    #[wasm_bindgen(js_name = isFinished)]
    pub fn is_finished(&self) -> bool {
        self.chunks.next == self.chunks.count
    }
}

/// Returns the token that lets a sender upload to the dropbox behind an upload link's fragment.
#[wasm_bindgen(js_name = dropboxUploadToken)]
pub fn dropbox_upload_token(fragment: &str) -> Result<String, JsError> {
    let address: DropboxAddress = fragment.parse()?;

    Ok(Token::from(address.upload_token()).expose())
}

/// Checks that a public key from the server is the one an upload link's fragment names.
#[wasm_bindgen(js_name = checkDropboxKey)]
pub fn check_dropbox_key(fragment: &str, public_key: &str) -> Result<(), JsError> {
    let address: DropboxAddress = fragment.parse()?;

    Ok(address.verify(&decode_public_key(public_key)?)?)
}

/// A new dropbox's keys, and the links and hashes that create it.
#[wasm_bindgen]
pub struct NewDropbox {
    secret: DropboxSecret,
    keys: DropboxKeys,
}

#[wasm_bindgen]
impl NewDropbox {
    #[wasm_bindgen(constructor)]
    pub fn new(passphrase: Option<String>) -> Result<NewDropbox, JsError> {
        let protection = match passphrase {
            Some(_) => Protection::LinkAndPassphrase,
            None => Protection::Link,
        };
        let secret = DropboxSecret::generate(protection)?;
        let keys = secret.derive_keys(passphrase.as_deref())?;

        Ok(Self { secret, keys })
    }

    /// The fragment of the owner's link.
    #[wasm_bindgen(js_name = ownerFragment)]
    pub fn owner_fragment(&self) -> String {
        self.secret.to_fragment()
    }

    /// The fragment of the link that senders use.
    #[wasm_bindgen(js_name = uploadFragment)]
    pub fn upload_fragment(&self) -> String {
        self.keys.public_key().address().to_fragment()
    }

    #[wasm_bindgen(js_name = publicKey)]
    pub fn public_key(&self) -> String {
        URL_SAFE_NO_PAD.encode(self.keys.public_key().to_bytes())
    }

    #[wasm_bindgen(js_name = uploadHash)]
    pub fn upload_hash(&self) -> String {
        Token::from(self.keys.public_key().address().upload_token())
            .hash()
            .to_string()
    }

    #[wasm_bindgen(js_name = ownerHash)]
    pub fn owner_hash(&self) -> String {
        Token::from(*self.keys.owner_token()).hash().to_string()
    }
}

/// Opens what a dropbox received, for its owner.
#[wasm_bindgen]
pub struct DropboxOpener(DropboxKeys);

#[wasm_bindgen]
impl DropboxOpener {
    #[wasm_bindgen(constructor)]
    pub fn new(fragment: &str, passphrase: Option<String>) -> Result<DropboxOpener, JsError> {
        let secret: DropboxSecret = fragment.parse()?;

        Ok(Self(secret.derive_keys(passphrase.as_deref())?))
    }

    #[wasm_bindgen(js_name = ownerToken)]
    pub fn owner_token(&self) -> String {
        Token::from(*self.0.owner_token()).expose()
    }

    /// Recovers an upload's share fragment from its sealed secret in base64.
    #[wasm_bindgen(js_name = openUpload)]
    pub fn open_upload(&self, sealed: &str) -> Result<String, JsError> {
        Ok(self.0.open(&STANDARD.decode(sealed)?)?.to_fragment())
    }
}

fn decode_public_key(encoded: &str) -> Result<DropboxPublicKey, JsError> {
    let bytes: [u8; 32] = URL_SAFE_NO_PAD
        .decode(encoded)?
        .try_into()
        .map_err(|_| JsError::new("the dropbox's key is malformed"))?;

    Ok(DropboxPublicKey::from(bytes))
}

#[derive(Default)]
struct Chunks {
    next: u64,
    count: u64,
    plaintext_size: u64,
}

impl Chunks {
    fn new(plaintext_size: u64) -> Self {
        Self {
            next: 0,
            count: chunk_count(plaintext_size),
            plaintext_size,
        }
    }

    /// Returns the next chunk's index, position, and plaintext size.
    fn next(&mut self) -> Result<(u64, ChunkPosition, usize), JsError> {
        if self.next == self.count {
            return Err(JsError::new("there are no more chunks"));
        }
        let index = self.next;
        self.next += 1;
        if self.next < self.count {
            return Ok((index, ChunkPosition::Middle, CHUNK_SIZE));
        }
        let size = usize::try_from(self.plaintext_size - index * CHUNK_SIZE as u64)?;

        Ok((index, ChunkPosition::Last, size))
    }
}
