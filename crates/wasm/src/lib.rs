//! zeroshare's encryption for browsers.
//!
//! [`Sealer`] and [`Opener`] number chunks themselves, so JavaScript can't reuse a nonce: a
//! [`PartSealer`] in another worker only seals the parts that [`Sealer::next_part`] hands out.

use base64::Engine;
use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use wasm_bindgen::prelude::*;
use zeroshare_crypto::{
    CHUNK_SIZE, ChunkPosition, ContentKey, DropboxAddress, DropboxKeys, DropboxPublicKey, DropboxSecret, Protection,
    ShareKeys, ShareSecret, TAG_SIZE, chunk_count,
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

    /// Hands out the next part of up to `chunks` chunks, for a [`PartSealer`] to seal. Each chunk
    /// is handed out once, so that no nonce is ever reused.
    #[wasm_bindgen(js_name = nextPart)]
    pub fn next_part(&mut self, chunks: u32) -> Result<PartPlan, JsError> {
        let (first_chunk, size) = self.chunks.claim(chunks.into())?;

        Ok(PartPlan { first_chunk, size })
    }

    /// The key that encrypts the content, for [`PartSealer`]s in other workers. It must never
    /// leave the device.
    #[wasm_bindgen(js_name = contentKey)]
    pub fn content_key(&self) -> Vec<u8> {
        self.keys.content().to_bytes().to_vec()
    }

    #[wasm_bindgen(js_name = chunkCount)]
    pub fn chunk_count(&self) -> u64 {
        self.chunks.count
    }
}

/// A part to seal: its first chunk, and how many bytes of plaintext it holds.
#[wasm_bindgen]
pub struct PartPlan {
    first_chunk: u64,
    size: usize,
}

#[wasm_bindgen]
impl PartPlan {
    #[wasm_bindgen(getter, js_name = firstChunk)]
    pub fn first_chunk(&self) -> u64 {
        self.first_chunk
    }

    #[wasm_bindgen(getter)]
    pub fn size(&self) -> usize {
        self.size
    }
}

/// Seals parts that a [`Sealer`] handed out, in a worker of its own, so that several encrypt at once.
#[wasm_bindgen]
pub struct PartSealer {
    key: ContentKey,
    chunks: u64,
}

#[wasm_bindgen]
impl PartSealer {
    /// Takes the [`Sealer::content_key`] and [`Sealer::chunk_count`] of the share.
    #[wasm_bindgen(constructor)]
    pub fn new(key: &[u8], chunks: u64) -> Result<PartSealer, JsError> {
        let key: [u8; 32] = key.try_into().map_err(|_| JsError::new("a content key has 32 bytes"))?;

        Ok(Self {
            key: ContentKey::from_bytes(key),
            chunks,
        })
    }

    /// Encrypts a part whose plaintext starts at chunk `first_chunk`.
    pub fn seal(&self, first_chunk: u64, plaintext: &[u8]) -> Result<Vec<u8>, JsError> {
        Ok(self.key.seal_part(first_chunk, self.chunks, plaintext)?)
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

    /// Makes `chunk` the next one to decrypt, to read part of the content. Each chunk's index
    /// is part of its nonce, so a chunk only decrypts at its own place.
    pub fn seek(&mut self, chunk: u64) -> Result<(), JsError> {
        if chunk >= self.chunks.count {
            return Err(JsError::new("there's no such chunk"));
        }
        self.chunks.next = chunk;

        Ok(())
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

    /// Hands out up to `count` chunks: the first one's index, and their plaintext size.
    fn claim(&mut self, count: u64) -> Result<(u64, usize), JsError> {
        if self.next == self.count {
            return Err(JsError::new("there are no more chunks"));
        }
        let first = self.next;
        self.next = first.saturating_add(count.max(1)).min(self.count);
        let end = (self.next * CHUNK_SIZE as u64).min(self.plaintext_size);

        Ok((first, usize::try_from(end - first * CHUNK_SIZE as u64)?))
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
