use app::mail::{AccountDeleted, AccountSuspended};
use app::models::{ApiToken, Share, ShareStatus, User, share_id};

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
    app.get("/admin/shares").await.assert_redirect_to("/login");
    for path in [
        "/admin",
        "/admin/accounts",
        &format!("/admin/accounts/{}", someone.id),
        "/admin/shares",
        "/fr/admin/shares",
    ] {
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
        .with_ip([203, 0, 113, 7])
        .json(new_share())
        .await
        .assert_created();
    let mut available = ready_share(Some(&someone), 1).await;
    update!(available {
        size: 5_000_000_000_i64,
        sender_ip: Some("203.0.113.7".to_owned())
    })
    .await
    .unwrap();
    let mut held = ready_share(None, 2).await;
    update!(held {
        held_at: Some(laravel::now().timestamp())
    })
    .await
    .unwrap();
    let mut expired = ready_share(None, 3).await;
    update!(expired {
        expires_at: laravel::now().minus(1.minutes()).timestamp()
    })
    .await
    .unwrap();
    app::stats::count_sent(1_000, true, false).await.unwrap();
    app::stats::count_sent(2_000, false, true).await.unwrap();
    app::stats::count_download(5_000_000_000).await.unwrap();
    app::stats::count_download(1_000).await.unwrap();

    let today = app::stats::day_of(&laravel::now()).to_string();
    app.get("/admin")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/Overview")
        .equals("attention.openReports", 0)
        .equals("attention.heldShares", 1)
        .equals("headline.availableShares", 1)
        .equals("headline.availableBytes", 5_000_000_000_i64)
        .equals("headline.storedBytes", 5_000_002_064_i64)
        .equals("headline.sentThisWeek", 2)
        .equals("headline.bytesThisWeek", 3_000)
        // A week before counting started can't be compared with.
        .equals("headline.sentLastWeek", serde_json::Value::Null)
        .equals("headline.accounts", 2)
        .equals("headline.newAccountsThisWeek", 2)
        .has_count("days", 30)
        // Today's storage is the live total rather than the last hourly count.
        .equals("days.29.storedBytes", 5_000_002_064_i64)
        .equals("days.28.storedBytes", serde_json::Value::Null)
        .equals("capacity.downloadsThisWeek", 2)
        .equals("capacity.downloadedThisWeek", 5_000_001_000_i64)
        .equals("capacity.downloadedLastWeek", serde_json::Value::Null)
        .has_count("capacity.sizes", 5)
        .equals("capacity.sizes.0.to", 10_000_000)
        .equals("capacity.sizes.0.shares", 2)
        .equals("capacity.sizes.3.shares", 1)
        .equals("capacity.sizes.3.bytes", 5_000_000_000_i64)
        .equals("capacity.sizes.4.to", serde_json::Value::Null)
        .equals("capacity.largest", 5_000_000_000_i64)
        .equals("capacity.limit", 50_000_000_000_i64)
        .equals("days.29.day", today.as_str())
        .equals("days.29.shares", 2)
        .equals("days.0.shares", 0)
        .equals("countingSince", today.as_str())
        .equals("storage.available.shares", 1)
        .equals("storage.held.shares", 1)
        .equals("storage.expired.shares", 1)
        .equals("storage.uploading.shares", 1)
        .equals("storage.uploading.bytes", 64)
        .equals("topSenders.accounts.0.email", "someone@example.com")
        .equals("topSenders.accounts.0.shares", 2)
        .equals("topSenders.addresses.0.ip", "203.0.113.7")
        .equals("topSenders.addresses.0.shares", 2)
        .equals("others.byAccountsThisWeek", 1)
        .equals("others.toDropboxesThisWeek", 1);
}

#[laravel::test(app = admin_app)]
async fn the_hourly_storage_count_keeps_the_last_of_each_day(_app: Application) {
    ready_share(None, 1).await;
    app::stats::count_storage().await.unwrap();
    ready_share(None, 2).await;
    app::stats::count_storage().await.unwrap();

    let today = app::stats::day_of(&laravel::now());
    let days = app::stats::days(today, today).await.unwrap();
    assert_eq!(days[0].stored_bytes, Some(2_000));
}

#[laravel::test(app = admin_app)]
async fn the_overview_links_to_held_shares(app: Application) {
    let admin = account("admin@example.com", true).await;
    ready_share(None, 1).await;
    let mut held = ready_share(None, 2).await;
    update!(held {
        held_at: Some(laravel::now().timestamp())
    })
    .await
    .unwrap();

    app.get("/admin/shares?held=true")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("held", true)
        .equals("shares.total", 1)
        .equals("shares.data.0.status", "held");
}

#[laravel::test(app = admin_app)]
async fn every_admin_page_shows_what_waits_and_no_other_page_does(app: Application) {
    let admin = account("admin@example.com", true).await;
    let mut held = ready_share(None, 1).await;
    update!(held {
        held_at: Some(laravel::now().timestamp())
    })
    .await
    .unwrap();

    app.get("/fr/admin/accounts")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("attention.openReports", 0)
        .equals("attention.heldShares", 1);
    app.get("/account")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("attention", serde_json::Value::Null);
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

async fn ready_share(sender: Option<&User>, sent_minutes_ago: i64) -> Share {
    create!(Share {
        status: ShareStatus::Ready,
        manifest: "c2VhbGVk",
        size: 1_000,
        object_key: format!("shares/{sent_minutes_ago}"),
        upload_id: "finished",
        access_hash: Token::generate().unwrap().hash().to_string(),
        owner_hash: Token::generate().unwrap().hash().to_string(),
        user_id: sender.map(|user| user.id),
        expires_at: laravel::now().plus(1.hours()),
        created_at: laravel::now().minus(sent_minutes_ago.minutes()),
    })
    .await
    .unwrap()
}

#[laravel::test(app = admin_app)]
async fn admins_page_through_every_share_newest_first(app: Application) {
    let admin = account("admin@example.com", true).await;
    let someone = account("someone@example.com", false).await;
    for minutes_ago in 3..30 {
        ready_share(None, minutes_ago).await;
    }
    let mut newest = ready_share(Some(&someone), 1).await;
    update!(newest {
        title: Some("Holiday photos".to_owned()),
        max_downloads: Some(1_i64),
        downloads: 1_i64,
    })
    .await
    .unwrap();
    let mut held = ready_share(Some(&someone), 2).await;
    update!(held {
        held_at: Some(laravel::now().timestamp())
    })
    .await
    .unwrap();

    app.get("/admin/shares")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("admin/Shares")
        .equals("shares.total", 29)
        .equals("shares.last_page", 2)
        .has_count("shares.data", 25)
        .equals("shares.data.0.title", "Holiday photos")
        .equals("shares.data.0.status", "usedUp")
        .equals("shares.data.0.downloads", 1)
        .equals("shares.data.0.maxDownloads", 1)
        .equals("shares.data.0.sender.email", "someone@example.com")
        .equals("shares.data.1.status", "held")
        .equals("shares.data.2.status", "available")
        .equals("shares.data.2.sender", serde_json::Value::Null)
        .missing("shares.data.0.manifest")
        .missing("shares.data.0.accessHash")
        .missing("shares.data.0.access_hash");

    app.get("/admin/shares?page=2")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("shares.current_page", 2)
        .has_count("shares.data", 4);
}

#[laravel::test(app = admin_app)]
async fn admins_see_the_address_a_share_was_uploaded_from(app: Application) {
    let admin = account("admin@example.com", true).await;
    let someone = account("someone@example.com", false).await;
    let token = api_token(&someone).await;
    app.post("/api/shares")
        .token(token.expose())
        .with_ip([203, 0, 113, 7])
        .json(new_share())
        .await
        .assert_created();

    app.get("/admin/shares")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("shares.data.0.senderIp", "203.0.113.7")
        .equals("shares.data.0.status", "uploading");
}

fn behind_a_proxy() -> Application {
    app::testing::configure()
        .with_envs([("ZEROSHARE_TRUSTED_PROXIES", "10.0.0.0/8, 192.168.1.10")])
        .create()
}

async fn upload_through_a_proxy(app: &Application, proxy: [u8; 4]) -> String {
    let someone = account("someone@example.com", false).await;
    let token = api_token(&someone).await;
    app.post("/api/shares")
        .token(token.expose())
        .with_ip(proxy)
        .header("x-forwarded-for", "203.0.113.9")
        .json(new_share())
        .await
        .assert_created();

    Share::query().first().await.unwrap().unwrap().sender_ip.unwrap()
}

#[laravel::test(app = behind_a_proxy)]
async fn shares_keep_the_sender_address_that_a_trusted_proxy_forwards(app: Application) {
    assert_eq!(upload_through_a_proxy(&app, [10, 1, 2, 3]).await, "203.0.113.9");
}

#[laravel::test(app = behind_a_proxy)]
async fn other_proxies_cannot_choose_the_address_a_share_keeps(app: Application) {
    assert_eq!(upload_through_a_proxy(&app, [198, 51, 100, 4]).await, "198.51.100.4");
}

#[laravel::test(app = admin_app)]
async fn admins_find_shares_by_title_sender_address_or_id(app: Application) {
    let admin = account("admin@example.com", true).await;
    let someone = account("someone@example.com", false).await;
    let mut titled = ready_share(None, 1).await;
    update!(titled {
        title: Some("Quarterly report".to_owned())
    })
    .await
    .unwrap();
    ready_share(Some(&someone), 2).await;
    let mut uploaded = ready_share(None, 3).await;
    update!(uploaded {
        sender_ip: Some("198.51.100.23".to_owned())
    })
    .await
    .unwrap();
    let other = ready_share(None, 4).await;
    for minutes_ago in 5..35 {
        let mut share = ready_share(None, minutes_ago).await;
        update!(share {
            title: Some(format!("Batch {minutes_ago}"))
        })
        .await
        .unwrap();
    }

    for (search, total) in [
        ("quarterly", 1),
        ("SOMEONE@example", 1),
        ("198.51.100", 1),
        (share_id::encode(other.id).unwrap().as_str(), 1),
        ("nothing like it", 0),
        ("  ", 34),
    ] {
        app.get(format!("/admin/shares?search={}", urlencoding(search)))
            .acting_as(&admin)
            .await
            .assert_inertia()
            .equals("shares.total", total);
    }

    app.get("/admin/shares?search=batch")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("shares.total", 30)
        .equals("search", "batch")
        .satisfies("shares.next_page_url", |url: String| {
            url.ends_with("/admin/shares?search=batch&page=2")
        });
}

#[laravel::test(app = admin_app)]
async fn admins_list_the_shares_from_one_address_exactly(app: Application) {
    let admin = account("admin@example.com", true).await;
    for (minutes_ago, ip) in [(1, "198.51.100.23"), (2, "198.51.100.230"), (3, "198.51.100.23")] {
        let mut share = ready_share(None, minutes_ago).await;
        update!(share {
            sender_ip: Some(ip.to_owned())
        })
        .await
        .unwrap();
    }
    ready_share(None, 4).await;

    app.get("/admin/shares?ip=198.51.100.23")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("ip", "198.51.100.23")
        .equals("shares.total", 2)
        .satisfies("shares.data", |shares: Vec<serde_json::Value>| {
            shares.iter().all(|share| share["senderIp"] == "198.51.100.23")
        });
    app.get("/admin/shares?ip=198.51.100.23&search=nothing+like+it")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("shares.total", 0);
    app.get("/admin/shares?ip=+")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("ip", serde_json::Value::Null)
        .equals("shares.total", 4);
}

/// Runs a batch action as `admin`, and checks the toast it leaves on the next page.
async fn batch(app: &Application, admin: &User, action: &str, shares: &[&Share], toast: &str) {
    let mut ids: Vec<String> = shares.iter().map(|share| share_id::encode(share.id).unwrap()).collect();
    // A share deleted in another tab meanwhile is skipped.
    ids.push(share_id::encode(999_999).unwrap());
    let done = app
        .post("/admin/shares/batch")
        .acting_as(admin)
        .from("/admin/shares")
        .json(json!({ "action": action, "ids": ids }))
        .await;
    done.assert_redirect_to("/admin/shares");

    app.get("/admin/shares")
        .acting_as(admin)
        .with_cookies_from(&done)
        .await
        .assert_inertia()
        .flash("flux:toast", json!({ "text": toast, "variant": "success" }));
}

#[laravel::test(app = admin_app)]
async fn admins_hold_release_and_delete_several_shares_at_once(app: Application) {
    let admin = account("admin@example.com", true).await;
    let (first, second, third) = (
        ready_share(None, 1).await,
        ready_share(None, 2).await,
        ready_share(None, 3).await,
    );
    let held = |share: &Share| {
        let id = share.id;
        async move { Share::find_or_fail(id).await.unwrap().held_at.is_some() }
    };

    let toast = "2 shares held: nobody can download them, and they won’t be deleted.";
    batch(&app, &admin, "hold", &[&first, &second], toast).await;
    assert!(held(&first).await && held(&second).await && !held(&third).await);

    batch(&app, &admin, "release", &[&first], "Share released.").await;
    assert!(!held(&first).await && held(&second).await);

    batch(&app, &admin, "delete", &[&second, &third], "2 shares deleted.").await;
    // Deleted meanwhile, such as in another tab.
    batch(&app, &admin, "delete", &[&second], "Those shares are already gone.").await;
    app.assert_database_missing("shares", json!({ "id": second.id })).await;
    app.assert_database_missing("shares", json!({ "id": third.id })).await;
    app.assert_database_has("shares", json!({ "id": first.id })).await;
}

#[laravel::test(app = admin_app)]
async fn batches_need_an_action_some_shares_and_an_admin(app: Application) {
    let admin = account("admin@example.com", true).await;
    let someone = account("someone@example.com", false).await;
    let share = ready_share(None, 1).await;
    let id = share_id::encode(share.id).unwrap();

    for body in [
        json!({ "action": "publish", "ids": [id] }),
        json!({ "action": "delete", "ids": [] }),
        json!({ "action": "delete", "ids": vec![id.clone(); 101] }),
    ] {
        app.post("/admin/shares/batch")
            .acting_as(&admin)
            .json(body)
            .await
            .assert_unprocessable();
    }
    app.post("/admin/shares/batch")
        .acting_as(&someone)
        .json(json!({ "action": "delete", "ids": [id] }))
        .await
        .assert_not_found();
    app.assert_database_has("shares", json!({ "id": share.id })).await;
}

fn urlencoding(text: &str) -> String {
    text.replace(' ', "+").replace('@', "%40")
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
