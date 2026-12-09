use zeroshare_crypto::{
    CHUNK_SIZE, ChunkPosition, ContentKey, CryptoError, Protection, ShareKeys, ShareSecret, chunk_count, encrypted_size,
};

fn keys() -> ShareKeys {
    ShareSecret::generate(Protection::Link)
        .unwrap()
        .derive_keys(None)
        .unwrap()
}

#[test]
fn a_link_fragment_restores_the_same_keys() {
    let secret = ShareSecret::generate(Protection::Link).unwrap();
    let sealed = secret.derive_keys(None).unwrap().seal_manifest(b"names").unwrap();

    let restored: ShareSecret = secret.to_fragment().parse().unwrap();

    assert_eq!(
        restored.derive_keys(None).unwrap().open_manifest(&sealed).unwrap(),
        b"names"
    );
}

#[test]
fn a_passphrase_is_required_and_must_match() {
    let secret = ShareSecret::generate(Protection::LinkAndPassphrase).unwrap();
    let sealed = secret
        .derive_keys(Some("correct"))
        .unwrap()
        .seal_manifest(b"names")
        .unwrap();
    let restored: ShareSecret = secret.to_fragment().parse().unwrap();

    assert_eq!(restored.derive_keys(None).unwrap_err(), CryptoError::PassphraseRequired);
    let wrong = restored.derive_keys(Some("wrong")).unwrap();
    assert_eq!(wrong.open_manifest(&sealed), Err(CryptoError::Decrypt));
    assert_ne!(
        wrong.access_token(),
        restored.derive_keys(Some("correct")).unwrap().access_token()
    );
    assert_eq!(
        restored
            .derive_keys(Some("correct"))
            .unwrap()
            .open_manifest(&sealed)
            .unwrap(),
        b"names"
    );
}

#[test]
fn chunks_cannot_be_altered_reordered_truncated_or_moved_between_shares() {
    let keys = keys();
    let mut sealed = b"chunk".to_vec();
    keys.seal_chunk(3, ChunkPosition::Middle, &mut sealed).unwrap();

    let mut opened = sealed.clone();
    keys.open_chunk(3, ChunkPosition::Middle, &mut opened).unwrap();
    assert_eq!(opened, b"chunk");

    let mut altered = sealed.clone();
    altered[0] ^= 1;
    assert_eq!(
        keys.open_chunk(3, ChunkPosition::Middle, &mut altered),
        Err(CryptoError::Decrypt)
    );
    assert_eq!(
        keys.open_chunk(2, ChunkPosition::Middle, &mut sealed.clone()),
        Err(CryptoError::Decrypt)
    );
    assert_eq!(
        keys.open_chunk(3, ChunkPosition::Last, &mut sealed.clone()),
        Err(CryptoError::Decrypt)
    );
    assert_eq!(
        self::keys().open_chunk(3, ChunkPosition::Middle, &mut sealed),
        Err(CryptoError::Decrypt)
    );
}

#[test]
fn fragments_are_short_and_keep_every_bit() {
    for protection in [Protection::Link, Protection::LinkAndPassphrase] {
        for _ in 0..1000 {
            let fragment = ShareSecret::generate(protection).unwrap().to_fragment();
            let restored: ShareSecret = fragment.parse().unwrap();

            assert_eq!(fragment.len(), 22);
            assert_eq!(restored.protection(), protection);
            assert_eq!(restored.to_fragment(), fragment);
        }
    }
}

#[test]
fn malformed_fragments_are_rejected() {
    let fragment = ShareSecret::generate(Protection::Link).unwrap().to_fragment();

    for malformed in [
        "",
        "AQ",
        "this is not base64 at!",
        &fragment[1..],
        &format!("{fragment}A"),
    ] {
        assert_eq!(
            malformed.parse::<ShareSecret>().unwrap_err(),
            CryptoError::MalformedSecret,
            "{malformed:?}"
        );
    }
    // The last character's low 4 bits are the version and protection, and `E` sets them to version 2.
    let future = format!("{}E", &fragment[..21]);
    assert_eq!(
        future.parse::<ShareSecret>().unwrap_err(),
        CryptoError::UnsupportedVersion(2)
    );
}

#[test]
fn a_content_key_rebuilt_from_its_bytes_opens_what_the_share_sealed() {
    let keys = keys();
    let mut chunk = b"content".to_vec();
    keys.seal_chunk(7, ChunkPosition::Last, &mut chunk).unwrap();

    let elsewhere = ContentKey::from_bytes(*keys.content().to_bytes());
    elsewhere.open_chunk(7, ChunkPosition::Last, &mut chunk).unwrap();
    assert_eq!(chunk, b"content");
}

#[test]
fn parts_sealed_apart_match_the_content_sealed_in_order() {
    let keys = keys();
    let plaintext: Vec<u8> = (0..CHUNK_SIZE * 5 / 2).map(|byte| (byte % 251) as u8).collect();
    let chunks = chunk_count(plaintext.len() as u64);
    let content = keys.content();

    // The second part ends in the short last chunk.
    let mut apart = content.seal_part(0, chunks, &plaintext[..CHUNK_SIZE * 2]).unwrap();
    apart.extend(content.seal_part(2, chunks, &plaintext[CHUNK_SIZE * 2..]).unwrap());

    let mut in_order = Vec::new();
    for (index, piece) in (0..).zip(plaintext.chunks(CHUNK_SIZE)) {
        let mut chunk = piece.to_vec();
        let position = if index + 1 == chunks {
            ChunkPosition::Last
        } else {
            ChunkPosition::Middle
        };
        keys.seal_chunk(index, position, &mut chunk).unwrap();
        in_order.extend(chunk);
    }
    assert_eq!(apart, in_order);
    assert_eq!(apart.len() as u64, encrypted_size(plaintext.len() as u64));
}

#[test]
fn empty_content_still_has_its_last_chunk() {
    let sealed = keys().content().seal_part(0, chunk_count(0), &[]).unwrap();
    assert_eq!(sealed.len() as u64, encrypted_size(0));
}
