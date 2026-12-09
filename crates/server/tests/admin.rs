use app::mail::{AccountDeleted, AccountSuspended};
use app::models::{ApiToken, Share, ShareStatus, User};

use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::prelude::*;
use zeroshare_protocol::Token;

fn admin_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("ZEROSHARE_EMAIL_LINKS", "true"),
            ("ZEROSHARE_CONTACT_EMAIL", "abuse@example.com"),
        ])
        .create()
}

async fn account(email: &str, is_admin: bool) -> User {
    create!(User {
        name: "Taylor",
        email,
        email_verified_at: laravel::now(),
        is_admin,
    })
    .await
    .unwrap()
}

async fn api_token(user: &User) -> Token {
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

fn new_share() -> serde_json::Value {
    let (owner, access) = (Token::generate().unwrap(), Token::generate().unwrap());
    json!({
        "manifest": "c2VhbGVk",
        "size": 64,
        "access_hash": access.hash(),
        "owner_hash": owner.hash(),
        "expires_in": 3600,
    })
}

#[laravel::test(app = admin_app)]
async fn only_admins_find_the_admin_pages(app: Application) {
    let someone = account("someone@example.com", false).await;

    app.get("/admin").await.assert_redirect_to("/login");
    for path in ["/admin", "/admin/accounts", &format!("/admin/accounts/{}", someone.id)] {
        app.get(path).acting_as(&someone).await.assert_not_found();
    }
    app.delete(format!("/admin/accounts/{}", someone.id))
        .acting_as(&someone)
        .await
        .assert_not_found();
}

#[laravel::test(app = admin_app)]
async fn admins_see_how_the_server_is_used(app: Application) {
    let admin = account("admin@example.com", true).await;
    let someone = account("someone@example.com", false).await;
    let token = api_token(&someone).await;
    app.post("/api/shares")
        .token(token.expose())
        .json(new_share())
        .await
        .assert_created();
    create!(Share {
        status: ShareStatus::Ready,
        manifest: "c2VhbGVk",
        size: 5_000_000_000,
        object_key: "shares/sent",
        upload_id: "finished",
        access_hash: Token::generate().unwrap().hash().to_string(),
        owner_hash: Token::generate().unwrap().hash().to_string(),
        user_id: someone.id,
        expires_at: laravel::now().plus(1.hours()),
    })
    .await
    .unwrap();

    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/Overview")
        .equals("accounts.total", 2)
        .equals("accounts.tokens", 1)
        .equals("storage.uploading", 1)
        .equals("storage.liveShares", 1)
        .equals("storage.liveBytes", 5_000_000_000_i64)
        .equals("storage.storedBytes", 5_000_000_064_i64)
        .equals("activity.bytesThisWeek", 5_000_000_000_i64);
}

#[laravel::test(app = admin_app)]
async fn admins_find_accounts_by_address_or_name(app: Application) {
    let admin = account("admin@example.com", true).await;
    account("someone@example.com", false).await;
    create!(User {
        name: "Robin Banks",
        email: "robin@example.org"
    })
    .await
    .unwrap();

    app.get("/admin/accounts")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/Accounts")
        .equals("accounts.total", 3);
    app.get("/admin/accounts?search=robin")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("accounts.total", 1)
        .equals("accounts.data.0.email", "robin@example.org")
        .equals("accounts.data.0.verified", false);
    app.get("/admin/accounts?search=Banks")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("accounts.total", 1);
}

#[laravel::test(app = admin_app)]
async fn suspended_accounts_are_signed_out_and_cannot_send_until_the_suspension_is_lifted(app: Application) {
    let admin = account("admin@example.com", true).await;
    let someone = account("someone@example.com", false).await;
    let token = api_token(&someone).await;
    let suspension = format!("/admin/accounts/{}/suspension", someone.id);

    let suspending = app.post(&suspension).acting_as(&admin).await;
    suspending.assert_redirect();
    app.get(format!("/admin/accounts/{}", someone.id))
        .acting_as(&admin)
        .with_cookies_from(&suspending)
        .await
        .assert_inertia()
        .flash("flux:toast.variant", "success");
    let suspended = User::find_or_fail(someone.id).await.unwrap();
    assert!(suspended.suspended_at.is_some());

    app.post("/api/shares")
        .token(token.expose())
        .json(new_share())
        .await
        .assert_unauthorized();
    app.get("/account")
        .acting_as(&suspended)
        .await
        .assert_redirect_to("/login");

    let lifted = app.delete(&suspension).acting_as(&admin).await;
    lifted.assert_redirect();
    app.get(format!("/admin/accounts/{}", someone.id))
        .acting_as(&admin)
        .with_cookies_from(&lifted)
        .await
        .assert_inertia()
        .flash("flux:toast.variant", "success");
    app.post("/api/shares")
        .token(token.expose())
        .json(new_share())
        .await
        .assert_created();
}

#[laravel::test(app = admin_app)]
async fn admins_delete_accounts_but_not_other_admins(app: Application) {
    let admin = account("admin@example.com", true).await;
    let other_admin = account("other-admin@example.com", true).await;
    let someone = account("someone@example.com", false).await;
    api_token(&someone).await;

    app.delete(format!("/admin/accounts/{}", other_admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();
    app.post(format!("/admin/accounts/{}/suspension", other_admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.delete(format!("/admin/accounts/{}", someone.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/accounts");
    app.assert_database_missing("users", json!({ "id": someone.id })).await;
    app.assert_database_missing("api_tokens", json!({ "user_id": someone.id }))
        .await;
}

#[laravel::test(app = admin_app)]
async fn the_admin_command_makes_an_account_an_admin_or_creates_one(app: Application) {
    let someone = account("someone@example.com", false).await;

    app.command("admin:grant Someone@Example.com").await.assert_successful();
    assert!(User::find_or_fail(someone.id).await.unwrap().is_admin);

    app.command("admin:grant new@example.com").await.assert_successful();
    let new = User::first_where(User::email.eq("new@example.com"))
        .await
        .unwrap()
        .unwrap();
    assert!(new.is_admin);
    assert!(new.email_verified_at.is_none());

    app.command("admin:revoke someone@example.com")
        .await
        .assert_successful();
    assert!(!User::find_or_fail(someone.id).await.unwrap().is_admin);
    app.command("admin:revoke nobody@example.com").await.assert_failed();
}

#[laravel::test(app = admin_app)]
async fn owners_hear_in_their_language_when_their_account_is_suspended_or_deleted(app: Application) {
    let mail = mail::fake();
    let admin = account("admin@example.com", true).await;
    let mut someone = account("someone@example.com", false).await;
    update!(someone { locale: "fr" }).await.unwrap();

    let suspension = format!("/admin/accounts/{}/suspension", someone.id);
    app.post(&suspension).acting_as(&admin).await.assert_redirect();
    app.post(&suspension).acting_as(&admin).await.assert_redirect();
    mail.assert_sent_times::<AccountSuspended>(1);
    mail.assert_sent_where::<AccountSuspended>(|email| {
        email.subject() == "Votre compte zeroshare est suspendu"
            && email.mailable().contact.as_deref()
                == Some("Si vous pensez qu’il s’agit d’une erreur, écrivez à abuse@example.com.")
    });

    app.delete(format!("/admin/accounts/{}", someone.id))
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin/accounts");
    mail.assert_sent_where::<AccountDeleted>(|email| email.subject() == "Votre compte zeroshare a été supprimé");
}
