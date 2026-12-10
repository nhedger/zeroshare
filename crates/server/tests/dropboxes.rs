//! These tests upload to the real bucket from `compose.yaml`.

use app::dropboxes;
use app::models::{Dropbox, Share};
use std::cell::RefCell;

use laravel::mail::{self, MailFake};
use laravel::testing::prelude::*;
use zeroshare_protocol::{CreatedDropbox, CreatedShare, DropboxContents, SignedPart, Token};

const CONTENT: &[u8] = b"pretend this is ciphertext";
const PUBLIC_KEY: &str = "pDszy1Jye7mhPnAz6x-fiE5D6_n_rp7FZfHwQd-ITzI";
const SEALED: &str = "c2VhbGVkIHNlY3JldCBzZWFsZWQgc2VjcmV0IHNlYWxlZCBzZWNyZXQgc2VhbGVkIHNlY3JldCBzZWFsZWQgcw==";

struct TestDropbox {
    id: String,
    owner: Token,
    upload: Token,
}

impl TestDropbox {
    async fn create(app: &Application, email: Option<&str>) -> Self {
        let (owner, upload) = (Token::generate().unwrap(), Token::generate().unwrap());
        let created = app
            .post("/api/dropboxes")
            .json(json!({
                "public_key": PUBLIC_KEY,
                "upload_hash": upload.hash(),
                "owner_hash": owner.hash(),
                "expires_in": 3 * 3600,
                "email": email,
            }))
            .await
            .assert_created()
            .json();
        let created: CreatedDropbox = serde_json::from_value(created).unwrap();

        Self {
            id: created.id,
            owner,
            upload,
        }
    }

    /// Uploads a share to the dropbox, and returns its ID.
    async fn send(&self, app: &Application) -> String {
        let share_owner = Token::generate().unwrap();
        let created = app
            .post("/api/shares")
            .token(self.upload.expose())
            .json(json!({
                "manifest": "c2VhbGVk",
                "size": CONTENT.len(),
                "access_hash": Token::generate().unwrap().hash(),
                "owner_hash": share_owner.hash(),
                "expires_in": 60,
                "max_downloads": 1,
                "dropbox": self.id,
                "sealed_secret": SEALED,
            }))
            .await
            .assert_created()
            .json();
        let created: CreatedShare = serde_json::from_value(created).unwrap();

        let parts = app
            .post(format!("/api/shares/{}/parts", created.id))
            .token(share_owner.expose())
            .json(json!({ "numbers": [1] }))
            .await
            .assert_ok()
            .json();
        let parts: Vec<SignedPart> = serde_json::from_value(parts).unwrap();
        let response = reqwest::Client::new()
            .put(&parts[0].url)
            .body(CONTENT)
            .send()
            .await
            .unwrap();
        let etag = response.headers()["etag"].to_str().unwrap().to_owned();
        app.post(format!("/api/shares/{}/completion", created.id))
            .token(share_owner.expose())
            .json(json!({ "parts": [{ "number": 1, "etag": etag }] }))
            .await
            .assert_no_content();

        created.id
    }

    async fn contents(&self, app: &Application) -> DropboxContents {
        let contents = app
            .get(format!("/api/dropboxes/{}/uploads", self.id))
            .token(self.owner.expose())
            .await
            .assert_ok()
            .json();

        serde_json::from_value(contents).unwrap()
    }
}

#[laravel::test]
async fn senders_see_the_key_and_the_owner_sees_the_uploads(app: Application) {
    let dropbox = TestDropbox::create(&app, None).await;

    app.get(format!("/api/dropboxes/{}", dropbox.id))
        .token(dropbox.upload.expose())
        .await
        .assert_ok()
        .assert_json(json!({ "public_key": PUBLIC_KEY, "notifies": false }));
    let upload = dropbox.send(&app).await;

    let contents = dropbox.contents(&app).await;
    assert_eq!(contents.uploads.len(), 1);
    assert_eq!(contents.uploads[0].id, upload);
    assert_eq!(contents.uploads[0].sealed_secret, SEALED);
    assert!(!contents.notifies);

    let share = Share::query().first().await.unwrap().unwrap();
    assert_eq!(share.max_downloads, None);
    let stored = Dropbox::query().first().await.unwrap().unwrap();
    assert_eq!(share.expires_at, stored.expires_at);
}

#[laravel::test]
async fn each_dropbox_token_only_grants_its_own_role(app: Application) {
    let dropbox = TestDropbox::create(&app, None).await;
    let path = format!("/api/dropboxes/{}", dropbox.id);

    app.get(&path).await.assert_not_found();
    app.get(&path).token(dropbox.owner.expose()).await.assert_not_found();
    app.get(format!("{path}/uploads"))
        .token(dropbox.upload.expose())
        .await
        .assert_not_found();
    app.delete(&path)
        .token(dropbox.upload.expose())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn uploads_need_the_dropbox_token_and_a_sealed_secret(app: Application) {
    let dropbox = TestDropbox::create(&app, None).await;
    let token = Token::generate().unwrap();
    let share = |sealed: Option<&str>| {
        json!({
            "manifest": "c2VhbGVk",
            "size": CONTENT.len(),
            "access_hash": token.hash(),
            "owner_hash": token.hash(),
            "expires_in": 60,
            "dropbox": dropbox.id,
            "sealed_secret": sealed,
        })
    };

    app.post("/api/shares")
        .token(token.expose())
        .json(share(Some(SEALED)))
        .await
        .assert_not_found();
    app.post("/api/shares")
        .token(dropbox.upload.expose())
        .json(share(None))
        .await
        .assert_unprocessable();
    app.post("/api/shares")
        .token(dropbox.upload.expose())
        .json(share(Some("c2hvcnQ=")))
        .await
        .assert_unprocessable();
    app.assert_database_empty("shares").await;
}

/// Opens the last confirmation link that was emailed, as its owner would.
async fn confirm_email(app: &Application, mail: &MailFake) {
    let url = RefCell::new(String::new());
    mail.assert_sent_where::<app::mail::ConfirmEmail>(|email| {
        *url.borrow_mut() = email.mailable().url.clone();
        true
    });
    let url = url.into_inner();
    let path = &url[url.find("/notifications/").expect("a confirmation link")..];
    app.post(path).await.assert_redirect_to("/");
}

#[laravel::test]
async fn the_owner_hears_of_arrivals_at_most_hourly(app: Application) {
    let mail = mail::fake();
    let dropbox = TestDropbox::create(&app, Some("owner@example.com")).await;
    confirm_email(&app, &mail).await;
    app.get(format!("/api/dropboxes/{}", dropbox.id))
        .token(dropbox.upload.expose())
        .await
        .assert_json(json!({ "notifies": true }));

    dropbox.send(&app).await;
    dropbox.send(&app).await;
    mail.assert_sent_times::<app::mail::FilesArrived>(1);
    mail.assert_sent_where::<app::mail::FilesArrived>(|sent| sent.has_to("owner@example.com"));

    app.travel(61.minutes());
    dropbox.send(&app).await;
    mail.assert_sent_times::<app::mail::FilesArrived>(2);
}

#[laravel::test]
async fn the_owner_hears_in_the_language_they_created_the_dropbox_in(app: Application) {
    let mail = mail::fake();
    let (owner, upload) = (Token::generate().unwrap(), Token::generate().unwrap());
    let created = app
        .post("/api/dropboxes")
        .json(json!({
            "public_key": PUBLIC_KEY,
            "upload_hash": upload.hash(),
            "owner_hash": owner.hash(),
            "expires_in": 3 * 3600,
            "email": "owner@example.com",
            "locale": "fr",
            "title": "Impôts 2026",
        }))
        .await
        .assert_created()
        .json();
    let created: CreatedDropbox = serde_json::from_value(created).unwrap();
    confirm_email(&app, &mail).await;

    TestDropbox {
        id: created.id,
        owner,
        upload,
    }
    .send(&app)
    .await;
    mail.assert_sent_where::<app::mail::FilesArrived>(|sent| {
        sent.subject() == "Nouveaux fichiers dans votre boîte de dépôt zeroshare « Impôts 2026 »"
            && sent.headers().iter().any(|(name, _)| name == "List-Unsubscribe")
            && sent.html().is_some_and(|html| {
                html.contains("seront supprimés le ")
                    && html.contains("votre boîte de dépôt zeroshare « Impôts 2026 »")
                    && html.contains("Ne plus recevoir ces e-mails")
            })
    });
}

#[laravel::test]
async fn deleting_a_dropbox_deletes_its_uploads(app: Application) {
    let dropbox = TestDropbox::create(&app, None).await;
    let first = dropbox.send(&app).await;
    dropbox.send(&app).await;

    app.delete(format!("/api/dropboxes/{}/uploads/{first}", dropbox.id))
        .token(dropbox.owner.expose())
        .await
        .assert_no_content();
    assert_eq!(dropbox.contents(&app).await.uploads.len(), 1);

    app.delete(format!("/api/dropboxes/{}", dropbox.id))
        .token(dropbox.owner.expose())
        .await
        .assert_no_content();
    app.assert_database_empty("shares").await;
    app.assert_database_empty("dropboxes").await;
}

#[laravel::test]
async fn expired_dropboxes_are_pruned_with_their_uploads(app: Application) -> laravel::Result<()> {
    let dropbox = TestDropbox::create(&app, None).await;
    dropbox.send(&app).await;

    dropboxes::prune().await?;
    assert_eq!(dropbox.contents(&app).await.uploads.len(), 1);

    app.travel(4.hours());
    app.get(format!("/api/dropboxes/{}", dropbox.id))
        .token(dropbox.upload.expose())
        .await
        .assert_not_found();
    app.get(format!("/api/dropboxes/{}/uploads", dropbox.id))
        .token(dropbox.owner.expose())
        .await
        .assert_not_found();

    // Downloads that started before it expired may still be running.
    dropboxes::prune().await?;
    app.assert_database_count("dropboxes", 1).await;

    app.travel(6.hours());
    dropboxes::prune().await?;
    app.assert_database_empty("shares").await;
    app.assert_database_empty("dropboxes").await;

    Ok(())
}

#[laravel::test]
async fn senders_and_the_owner_see_the_title(app: Application) {
    let (owner, upload) = (Token::generate().unwrap(), Token::generate().unwrap());
    let created = app
        .post("/api/dropboxes")
        .json(json!({
            "public_key": PUBLIC_KEY,
            "upload_hash": upload.hash(),
            "owner_hash": owner.hash(),
            "expires_in": 3600,
            "title": " Tax papers ",
        }))
        .await
        .assert_created()
        .json();
    let created: CreatedDropbox = serde_json::from_value(created).unwrap();

    app.get(format!("/api/dropboxes/{}", created.id))
        .token(upload.expose())
        .await
        .assert_json(json!({ "title": "Tax papers" }));
    app.get(format!("/api/dropboxes/{}/uploads", created.id))
        .token(owner.expose())
        .await
        .assert_json(json!({ "title": "Tax papers" }));
}
