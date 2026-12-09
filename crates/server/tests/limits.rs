//! These tests open uploads in the real bucket from `compose.yaml`.

use app::models::{ApiToken, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use zeroshare_protocol::{CreatedDropbox, Token};

const DAY: u64 = 24 * 3600;
const SEALED: &str = "c2VhbGVkIHNlY3JldCBzZWFsZWQgc2VjcmV0IHNlYWxlZCBzZWNyZXQgc2VhbGVkIHNlY3JldCBzZWFsZWQgcw==";

fn limits_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("ZEROSHARE_EMAIL_LINKS", "true"),
            ("ZEROSHARE_MAX_SIZE", "1000"),
            ("ZEROSHARE_MAX_EXPIRY", "86400"),
            ("ZEROSHARE_ACCOUNT_MAX_SIZE", "10000"),
            ("ZEROSHARE_ACCOUNT_MAX_EXPIRY", "604800"),
        ])
        .create()
}

async fn account() -> (User, Token) {
    let user = create!(User {
        name: "Taylor",
        email: "taylor@example.com",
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

    (user, token)
}

fn new_share(size: u64, expires_in: u64) -> serde_json::Value {
    json!({
        "manifest": "c2VhbGVk",
        "size": size,
        "access_hash": Token::generate().unwrap().hash(),
        "owner_hash": Token::generate().unwrap().hash(),
        "expires_in": expires_in,
    })
}

fn new_dropbox(upload: &Token, expires_in: u64) -> serde_json::Value {
    json!({
        "public_key": "pDszy1Jye7mhPnAz6x-fiE5D6_n_rp7FZfHwQd-ITzI",
        "upload_hash": upload.hash(),
        "owner_hash": Token::generate().unwrap().hash(),
        "expires_in": expires_in,
    })
}

fn upload_to(dropbox: &str, size: u64) -> serde_json::Value {
    json!({
        "manifest": "c2VhbGVk",
        "size": size,
        "access_hash": Token::generate().unwrap().hash(),
        "owner_hash": Token::generate().unwrap().hash(),
        "expires_in": 60,
        "dropbox": dropbox,
        "sealed_secret": SEALED,
    })
}

#[laravel::test(app = limits_app)]
async fn accounts_may_send_larger_shares_that_last_longer(app: Application) {
    let (_, token) = account().await;

    app.post("/api/shares")
        .json(new_share(5000, 3600))
        .await
        .assert_status(422);
    app.post("/api/shares")
        .json(new_share(500, 7 * DAY))
        .await
        .assert_status(422);
    app.post("/api/shares")
        .token(token.expose())
        .json(new_share(5000, 7 * DAY))
        .await
        .assert_created();
    app.post("/api/shares")
        .token(token.expose())
        .json(new_share(20_000, 3600))
        .await
        .assert_status(422);
}

#[laravel::test(app = limits_app)]
async fn accounts_may_keep_dropboxes_open_longer(app: Application) {
    let (_, token) = account().await;
    let upload = Token::generate().unwrap();

    app.post("/api/dropboxes")
        .json(new_dropbox(&upload, 7 * DAY))
        .await
        .assert_status(422);
    app.post("/api/dropboxes")
        .token(token.expose())
        .json(new_dropbox(&upload, 7 * DAY))
        .await
        .assert_created();
}

#[laravel::test(app = limits_app)]
async fn uploads_to_a_dropbox_follow_its_owners_limits(app: Application) {
    let (_, token) = account().await;
    let (guests, accounts) = (Token::generate().unwrap(), Token::generate().unwrap());
    let guests_dropbox: CreatedDropbox = serde_json::from_value(
        app.post("/api/dropboxes")
            .json(new_dropbox(&guests, 3600))
            .await
            .assert_created()
            .json(),
    )
    .unwrap();
    let accounts_dropbox: CreatedDropbox = serde_json::from_value(
        app.post("/api/dropboxes")
            .token(token.expose())
            .json(new_dropbox(&accounts, 3600))
            .await
            .assert_created()
            .json(),
    )
    .unwrap();

    app.post("/api/shares")
        .token(guests.expose())
        .json(upload_to(&guests_dropbox.id, 5000))
        .await
        .assert_status(422);
    app.post("/api/shares")
        .token(accounts.expose())
        .json(upload_to(&accounts_dropbox.id, 5000))
        .await
        .assert_created();

    app.get(format!("/d/{}", accounts_dropbox.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("maxSize", 10_000);
    app.get(format!("/d/{}", guests_dropbox.id))
        .await
        .assert_ok()
        .assert_inertia()
        .equals("maxSize", 1000);
}

#[laravel::test(app = limits_app)]
async fn guests_see_what_signing_in_would_raise(app: Application) {
    let (user, _) = account().await;

    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("maxSize", 1000)
        .equals("maxExpiry", DAY)
        .equals("accountLimits.maxSize", 10_000)
        .equals("accountLimits.maxExpiry", 7 * DAY);
    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("maxSize", 10_000)
        .equals("maxExpiry", 7 * DAY)
        .equals("accountLimits", serde_json::Value::Null);
    app.get("/dropbox")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("maxExpiry", 7 * DAY);
}

#[laravel::test]
async fn without_account_limits_guests_are_told_nothing_more(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("accountLimits", serde_json::Value::Null);
}
