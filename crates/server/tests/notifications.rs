//! Emails to senders about downloads, and confirming the addresses that emails go to. These tests
//! upload to the real bucket from `compose.yaml`.

use std::cell::RefCell;

use app::mail::{ConfirmEmail, FilesArrived, FilesDownloaded};
use app::models::{ApiToken, Dropbox, Share, User};
use laravel::mail::{self, MailFake};
use laravel::model::create;
use laravel::testing::prelude::*;
use zeroshare_protocol::{CreatedDropbox, CreatedShare, SignedPart, Token};

const CONTENT: &[u8] = b"pretend this is ciphertext";
const PUBLIC_KEY: &str = "pDszy1Jye7mhPnAz6x-fiE5D6_n_rp7FZfHwQd-ITzI";
const SEALED: &str = "c2VhbGVkIHNlY3JldCBzZWFsZWQgc2VjcmV0IHNlYWxlZCBzZWNyZXQgc2VhbGVkIHNlY3JldCBzZWFsZWQgcw==";

fn accounts_only_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("ZEROSHARE_EMAIL_LINKS", "true"),
            ("ZEROSHARE_NOTIFICATIONS_REQUIRE_ACCOUNT", "true"),
        ])
        .create()
}

struct Sent {
    id: String,
    access: Token,
    email_pending: bool,
}

/// Uploads a finished share that asks for emails at `email`, as the bearer of `token` if there's one.
async fn send(app: &Application, email: &str, token: Option<&Token>) -> Sent {
    let (owner, access) = (Token::generate().unwrap(), Token::generate().unwrap());
    let mut request = app.post("/api/shares").json(json!({
        "manifest": "c2VhbGVk",
        "size": CONTENT.len(),
        "access_hash": access.hash(),
        "owner_hash": owner.hash(),
        "expires_in": 3 * 3600,
        "max_downloads": 5,
        "title": "Holiday photos",
        "email": email,
        "locale": "fr",
    }));
    if let Some(token) = token {
        request = request.token(token.expose());
    }
    let created: CreatedShare = serde_json::from_value(request.await.assert_created().json()).unwrap();

    let parts = app
        .post(format!("/api/shares/{}/parts", created.id))
        .token(owner.expose())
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
        .token(owner.expose())
        .json(json!({ "parts": [{ "number": 1, "etag": etag }] }))
        .await
        .assert_no_content();

    Sent {
        id: created.id,
        access,
        email_pending: created.email_pending,
    }
}

async fn download(app: &Application, sent: &Sent) {
    app.post(format!("/api/shares/{}/downloads", sent.id))
        .token(sent.access.expose())
        .await
        .assert_ok();
}

/// The path of the last confirmation link that was emailed.
fn confirmation_path(mail: &MailFake) -> String {
    let url = RefCell::new(String::new());
    mail.assert_sent_where::<ConfirmEmail>(|email| {
        *url.borrow_mut() = email.mailable().url.clone();
        true
    });
    let url = url.into_inner();
    let path = url.find("/notifications/").expect("a confirmation link");

    url[path..].to_owned()
}

async fn account_token(email: &str) -> Token {
    let user = create!(User {
        email,
        email_verified_at: laravel::now(),
    })
    .await
    .unwrap();
    let token = Token::generate().unwrap();
    create!(ApiToken {
        user_id: user.id,
        name: "laptop",
        token_hash: token.hash().to_string(),
    })
    .await
    .unwrap();

    token
}

#[laravel::test]
async fn a_guest_hears_of_downloads_only_once_they_confirm(app: Application) {
    let mail = mail::fake();
    let sent = send(&app, "Sender@Example.com", None).await;
    assert!(sent.email_pending);
    mail.assert_sent_where::<ConfirmEmail>(|email| {
        email.has_to("sender@example.com") && email.subject() == "Confirmez votre adresse e-mail pour zeroshare"
    });

    download(&app, &sent).await;
    mail.assert_sent_times::<FilesDownloaded>(0);

    let path = confirmation_path(&mail);
    app.get(&path).await.assert_ok();
    app.post(&path).await.assert_redirect_to("/");

    download(&app, &sent).await;
    mail.assert_sent_times::<FilesDownloaded>(1);
    mail.assert_sent_where::<FilesDownloaded>(|email| {
        email.has_to("sender@example.com")
            && email.subject() == "« Holiday photos » a été téléchargé sur zeroshare"
            && email
                .html()
                .is_some_and(|html| html.contains("Holiday photos") && html.contains("Téléchargements restants : 3."))
    });
}

#[laravel::test]
async fn downloads_are_told_at_most_hourly(app: Application) {
    let mail = mail::fake();
    let token = account_token("taylor@example.com").await;
    let sent = send(&app, "taylor@example.com", Some(&token)).await;

    download(&app, &sent).await;
    download(&app, &sent).await;
    mail.assert_sent_times::<FilesDownloaded>(1);

    app.travel(61.minutes());
    download(&app, &sent).await;
    mail.assert_sent_times::<FilesDownloaded>(2);
}

#[laravel::test]
async fn an_accounts_own_address_needs_no_confirmation_but_others_do(app: Application) {
    let mail = mail::fake();
    let token = account_token("taylor@example.com").await;

    let own = send(&app, "taylor@example.com", Some(&token)).await;
    assert!(!own.email_pending);
    mail.assert_sent_times::<ConfirmEmail>(0);

    let other = send(&app, "someone@example.org", Some(&token)).await;
    assert!(other.email_pending);
    mail.assert_sent_times::<ConfirmEmail>(1);
}

#[laravel::test]
async fn a_tampered_or_lapsed_link_confirms_nothing(app: Application) {
    let mail = mail::fake();
    let sent = send(&app, "sender@example.com", None).await;
    let path = confirmation_path(&mail);

    let tampered = path.replace("signature=", "signature=0");
    app.post(&tampered).await.assert_redirect_to("/");
    download(&app, &sent).await;
    mail.assert_sent_times::<FilesDownloaded>(0);

    // The link lapses with the share.
    app.travel(4.hours());
    app.post(&path).await.assert_redirect_to("/");
    let share = Share::query().first().await.unwrap().unwrap();
    assert_eq!(share.email_confirmed_at, None);
}

#[laravel::test]
async fn an_address_gets_only_a_few_confirmation_emails_an_hour(app: Application) {
    let mail = mail::fake();
    for _ in 0..5 {
        send(&app, "victim@example.com", None).await;
    }
    mail.assert_sent_times::<ConfirmEmail>(5);

    let (owner, access) = (Token::generate().unwrap(), Token::generate().unwrap());
    app.post("/api/shares")
        .json(json!({
            "manifest": "c2VhbGVk",
            "size": CONTENT.len(),
            "access_hash": access.hash(),
            "owner_hash": owner.hash(),
            "expires_in": 3600,
            "email": "victim@example.com",
        }))
        .await
        .assert_status(429);
    mail.assert_sent_times::<ConfirmEmail>(5);
}

#[laravel::test(app = accounts_only_app)]
async fn the_operator_may_keep_emails_to_accounts(app: Application) {
    let mail = mail::fake();
    let (owner, access) = (Token::generate().unwrap(), Token::generate().unwrap());
    app.post("/api/shares")
        .json(json!({
            "manifest": "c2VhbGVk",
            "size": CONTENT.len(),
            "access_hash": access.hash(),
            "owner_hash": owner.hash(),
            "expires_in": 3600,
            "email": "guest@example.com",
        }))
        .await
        .assert_forbidden();
    app.post("/api/dropboxes")
        .json(json!({
            "public_key": PUBLIC_KEY,
            "upload_hash": Token::generate().unwrap().hash(),
            "owner_hash": Token::generate().unwrap().hash(),
            "expires_in": 3600,
            "email": "guest@example.com",
        }))
        .await
        .assert_forbidden();
    mail.assert_nothing_sent();

    let token = account_token("taylor@example.com").await;
    let sent = send(&app, "taylor@example.com", Some(&token)).await;
    download(&app, &sent).await;
    mail.assert_sent_times::<FilesDownloaded>(1);
}

#[laravel::test]
async fn a_dropbox_owner_hears_of_arrivals_once_they_confirm(app: Application) {
    let mail = mail::fake();
    let upload = Token::generate().unwrap();
    let created = app
        .post("/api/dropboxes")
        .json(json!({
            "public_key": PUBLIC_KEY,
            "upload_hash": upload.hash(),
            "owner_hash": Token::generate().unwrap().hash(),
            "expires_in": 3600,
            "email": "owner@example.com",
        }))
        .await
        .assert_created()
        .json();
    let created: CreatedDropbox = serde_json::from_value(created).unwrap();
    assert!(created.email_pending);
    app.get(format!("/api/dropboxes/{}", created.id))
        .token(upload.expose())
        .await
        .assert_json(json!({ "notifies": false }));

    let path = confirmation_path(&mail);
    app.post(&path).await.assert_redirect_to("/");
    app.get(format!("/api/dropboxes/{}", created.id))
        .token(upload.expose())
        .await
        .assert_json(json!({ "notifies": true }));

    let dropbox = Dropbox::query().first().await.unwrap().unwrap();
    app::dropboxes::notify(dropbox.id).await.unwrap();
    mail.assert_sent_times::<FilesArrived>(1);
}

#[laravel::test]
async fn uploads_to_a_dropbox_cant_ask_for_emails(app: Application) {
    let upload = Token::generate().unwrap();
    let created = app
        .post("/api/dropboxes")
        .json(json!({
            "public_key": PUBLIC_KEY,
            "upload_hash": upload.hash(),
            "owner_hash": Token::generate().unwrap().hash(),
            "expires_in": 3600,
        }))
        .await
        .assert_created()
        .json();
    let created: CreatedDropbox = serde_json::from_value(created).unwrap();

    app.post("/api/shares")
        .token(upload.expose())
        .json(json!({
            "manifest": "c2VhbGVk",
            "size": CONTENT.len(),
            "access_hash": Token::generate().unwrap().hash(),
            "owner_hash": Token::generate().unwrap().hash(),
            "expires_in": 3600,
            "dropbox": created.id,
            "sealed_secret": SEALED,
            "email": "sender@example.com",
        }))
        .await
        .assert_unprocessable();
}

/// The path and query of a link in an email, to request it from the test app.
fn path_of(url: &str) -> String {
    let after_scheme = &url[url.find("://").expect("an absolute link") + 3..];

    after_scheme[after_scheme.find('/').unwrap_or(after_scheme.len())..].to_owned()
}

/// The last download email's links: the page that stops emails, and its `List-Unsubscribe` headers.
fn unsubscribe_links(mail: &MailFake) -> (String, Vec<(String, String)>) {
    let found = RefCell::new((String::new(), Vec::new()));
    mail.assert_sent_where::<FilesDownloaded>(|email| {
        *found.borrow_mut() = (email.mailable().unsubscribe_url.clone(), email.headers().to_vec());
        email
            .html()
            .is_some_and(|html| html.contains("Ne plus recevoir ces e-mails"))
    });

    found.into_inner()
}

#[laravel::test]
async fn the_link_in_the_email_stops_further_emails(app: Application) {
    let mail = mail::fake();
    let token = account_token("sender@example.com").await;
    let sent = send(&app, "sender@example.com", Some(&token)).await;
    download(&app, &sent).await;
    let (url, _) = unsubscribe_links(&mail);
    let path = path_of(&url);

    app.get(&path)
        .await
        .assert_ok()
        .assert_inertia()
        .component("StopEmails")
        .equals("email", "sender@example.com")
        .equals("kind", "shares");
    app.post(&path).await.assert_redirect_to("/");

    app.travel(61.minutes());
    download(&app, &sent).await;
    mail.assert_sent_times::<FilesDownloaded>(1);
    // Once stopped, the link says so instead of asking again.
    app.get(&path).await.assert_redirect_to("/");
}

#[laravel::test]
async fn mail_clients_stop_emails_in_one_click(app: Application) {
    let mail = mail::fake();
    let token = account_token("sender@example.com").await;
    let sent = send(&app, "sender@example.com", Some(&token)).await;
    download(&app, &sent).await;
    let (_, headers) = unsubscribe_links(&mail);
    let header = |name: &str| {
        headers
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
            .unwrap_or_else(|| panic!("a {name} header"))
    };
    assert_eq!(header("List-Unsubscribe-Post"), "List-Unsubscribe=One-Click");
    let one_click = header("List-Unsubscribe");
    let path = path_of(one_click.trim_start_matches('<').trim_end_matches('>'));
    assert!(path.starts_with("/api/notifications/shares/"));

    let unsigned = path.split('?').next().unwrap();
    app.post(unsigned).await.assert_forbidden();
    app.post(&path).await.assert_no_content();

    app.travel(61.minutes());
    download(&app, &sent).await;
    mail.assert_sent_times::<FilesDownloaded>(1);
}
