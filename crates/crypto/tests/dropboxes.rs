use zeroshare_crypto::{
    CryptoError, DropboxAddress, DropboxPublicKey, DropboxSecret, Protection, SEALED_SECRET_SIZE, ShareSecret,
};

#[test]
fn only_the_owner_can_open_an_uploads_secret() {
    let owner = DropboxSecret::generate(Protection::Link)
        .unwrap()
        .derive_keys(None)
        .unwrap();
    let upload = ShareSecret::generate(Protection::Link).unwrap();

    let sealed = owner.public_key().seal(&upload).unwrap();

    assert_eq!(sealed.len(), SEALED_SECRET_SIZE);
    assert_eq!(owner.open(&sealed).unwrap().to_fragment(), upload.to_fragment());
    let someone_else = DropboxSecret::generate(Protection::Link)
        .unwrap()
        .derive_keys(None)
        .unwrap();
    assert_eq!(someone_else.open(&sealed).unwrap_err(), CryptoError::Decrypt);
}

#[test]
fn sealed_secrets_are_tamper_evident_and_never_repeat() {
    let owner = DropboxSecret::generate(Protection::Link)
        .unwrap()
        .derive_keys(None)
        .unwrap();
    let upload = ShareSecret::generate(Protection::Link).unwrap();
    let sealed = owner.public_key().seal(&upload).unwrap();

    assert_ne!(owner.public_key().seal(&upload).unwrap(), sealed);
    for index in [0, 31, 32, SEALED_SECRET_SIZE - 1] {
        let mut altered = sealed.clone();
        altered[index] ^= 1;
        assert_eq!(owner.open(&altered).unwrap_err(), CryptoError::Decrypt, "byte {index}");
    }
    assert_eq!(owner.open(&sealed[1..]).unwrap_err(), CryptoError::Decrypt);
}

#[test]
fn the_owner_link_restores_the_same_keys_and_needs_its_passphrase() {
    let secret = DropboxSecret::generate(Protection::LinkAndPassphrase).unwrap();
    let keys = secret.derive_keys(Some("correct")).unwrap();
    let restored: DropboxSecret = secret.to_fragment().parse().unwrap();

    assert_eq!(restored.derive_keys(None).unwrap_err(), CryptoError::PassphraseRequired);
    let again = restored.derive_keys(Some("correct")).unwrap();
    assert_eq!(again.public_key(), keys.public_key());
    assert_eq!(again.owner_token(), keys.owner_token());
    let wrong = restored.derive_keys(Some("wrong")).unwrap();
    assert_ne!(wrong.public_key(), keys.public_key());
    assert_ne!(wrong.owner_token(), keys.owner_token());
}

#[test]
fn the_upload_link_identifies_the_public_key() {
    let keys = DropboxSecret::generate(Protection::Link)
        .unwrap()
        .derive_keys(None)
        .unwrap();
    let address: DropboxAddress = keys.public_key().address().to_fragment().parse().unwrap();

    assert_eq!(address.verify(keys.public_key()), Ok(()));
    let other = DropboxSecret::generate(Protection::Link)
        .unwrap()
        .derive_keys(None)
        .unwrap();
    assert_eq!(address.verify(other.public_key()), Err(CryptoError::WrongDropboxKey));
    let copy = DropboxPublicKey::from(keys.public_key().to_bytes());
    assert_eq!(address.verify(&copy), Ok(()));
    assert_ne!(address.upload_token(), *keys.owner_token());
}

#[test]
fn passphrase_shares_cannot_be_sealed() {
    let keys = DropboxSecret::generate(Protection::Link)
        .unwrap()
        .derive_keys(None)
        .unwrap();
    let upload = ShareSecret::generate(Protection::LinkAndPassphrase).unwrap();

    assert_eq!(
        keys.public_key().seal(&upload).unwrap_err(),
        CryptoError::UnexpectedPassphrase
    );
}
