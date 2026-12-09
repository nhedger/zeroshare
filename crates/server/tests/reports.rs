use app::mail::{AccountSuspended, ShareReported};
use app::models::{ClaimantRole, Report, Share, ShareStatus, User, share_id};
use app::shares;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;
use zeroshare_protocol::Token;

fn reports_app() -> Application {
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

/// A share that finished uploading, and the token that downloads it.
async fn share(sender: Option<&User>) -> (Share, Token) {
    let access = Token::generate().unwrap();
    let share = create!(Share {
        status: ShareStatus::Ready,
        manifest: "c2VhbGVk",
        size: 64,
        object_key: "shares/reported",
        upload_id: "finished",
        access_hash: access.hash().to_string(),
        owner_hash: Token::generate().unwrap().hash().to_string(),
        user_id: sender.map(|user| user.id),
        expires_at: laravel::now().plus(1.hours()),
    })
    .await
    .unwrap();
    (share, access)
}

fn new_report(share: &Share) -> serde_json::Value {
    let id = share_id::encode(share.id).unwrap();
    json!({
        "share": id,
        "category": "phishing",
        "link": format!("https://zeroshare.test/s/{id}#the-key"),
        "description": "A fake invoice.",
    })
}

#[laravel::test(app = reports_app)]
async fn reports_need_the_full_link_and_are_announced_without_it(app: Application) {
    let mail = mail::fake();
    let admin = account("admin@example.com", true).await;
    let sender = account("sender@example.com", false).await;
    let (share, _) = share(Some(&sender)).await;

    let mut without_key = new_report(&share);
    without_key["link"] = json!(format!(
        "https://zeroshare.test/s/{}",
        share_id::encode(share.id).unwrap()
    ));
    app.post("/api/reports").json(without_key).await.assert_status(422);
    let mut other_share = new_report(&share);
    other_share["link"] = json!("https://zeroshare.test/s/other#the-key");
    app.post("/api/reports").json(other_share).await.assert_status(422);
    let mut unknown = new_report(&share);
    let missing = share_id::encode(share.id + 1).unwrap();
    unknown["share"] = json!(missing);
    unknown["link"] = json!(format!("https://zeroshare.test/s/{missing}#the-key"));
    app.post("/api/reports").json(unknown).await.assert_not_found();

    app.post("/api/reports")
        .json(new_report(&share))
        .await
        .assert_no_content();

    let report = Report::query().first().await.unwrap().unwrap();
    assert!(report.link.as_deref().unwrap().ends_with("#the-key"));
    assert_eq!(report.sender_email.as_deref(), Some("sender@example.com"));
    mail.assert_sent_times::<ShareReported>(1);
    mail.assert_sent_where::<ShareReported>(|email| email.has_to("abuse@example.com"));

    app.get("/abuse").await.assert_inertia().component("Report");
    app.get("/admin/reports").acting_as(&sender).await.assert_not_found();
    app.get("/admin/reports")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .component("admin/Reports")
        .equals("reports.0.category", "phishing")
        .equals("reports.0.description", "A fake invoice.")
        .equals("reports.0.sender.email", "sender@example.com")
        .equals("reports.0.share.available", true);
}

#[laravel::test(app = reports_app)]
async fn copyright_reports_come_from_the_rights_holder_or_their_representative(app: Application) {
    let (share, _) = share(None).await;
    let mut report = new_report(&share);
    report["category"] = json!("copyright");
    app.post("/api/reports").json(report.clone()).await.assert_status(422);

    report["claimant_role"] = json!("representative");
    report["rights_holder"] = json!("Example Records");
    report["work"] = json!("The album Example, released in 2026.");
    report["email"] = json!("lawyer@example.com");
    app.post("/api/reports").json(report.clone()).await.assert_status(422);

    report["declaration"] = json!(true);
    app.post("/api/reports").json(report).await.assert_no_content();
    let filed = Report::query().first().await.unwrap().unwrap();
    assert_eq!(filed.claimant_role, Some(ClaimantRole::Representative));
    assert_eq!(filed.rights_holder.as_deref(), Some("Example Records"));
}

#[laravel::test(app = reports_app)]
async fn resolving_a_report_clears_its_link_and_what_the_reporter_wrote(app: Application) {
    let admin = account("admin@example.com", true).await;
    let (share, _) = share(None).await;
    let mut report = new_report(&share);
    report["email"] = json!("reporter@example.com");
    app.post("/api/reports").json(report).await.assert_no_content();
    let report = Report::query().first().await.unwrap().unwrap();

    app.post(format!("/admin/reports/{}/resolution", report.id))
        .acting_as(&admin)
        .await
        .assert_redirect();

    let resolved = Report::find_or_fail(report.id).await.unwrap();
    assert!(resolved.resolved_at.is_some());
    assert_eq!(resolved.link, None);
    assert_eq!(resolved.description, None);
    assert_eq!(resolved.reporter_email, None);
}

#[laravel::test(app = reports_app)]
async fn held_shares_cant_be_downloaded_and_outlive_their_expiry_and_account(app: Application) {
    let admin = account("admin@example.com", true).await;
    let sender = account("sender@example.com", false).await;
    let (share, access) = share(Some(&sender)).await;
    let id = share_id::encode(share.id).unwrap();

    app.post(format!("/admin/shares/{id}/hold"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.get(format!("/api/shares/{id}"))
        .token(access.expose())
        .await
        .assert_not_found();

    app.travel(8.hours());
    shares::prune().await.unwrap();
    app.delete(format!("/admin/accounts/{}", sender.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    let held = Share::find_or_fail(share.id).await.unwrap();
    assert!(held.held_at.is_some());
    assert_eq!(held.user_id, None);

    app.delete(format!("/admin/shares/{id}/hold"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    shares::prune().await.unwrap();
    app.assert_database_missing("shares", json!({ "id": share.id })).await;
}

#[laravel::test(app = reports_app)]
async fn deleting_a_reported_share_resolves_its_reports(app: Application) {
    let admin = account("admin@example.com", true).await;
    let (share, _) = share(None).await;
    app.post("/api/reports")
        .json(new_report(&share))
        .await
        .assert_no_content();
    let id = share_id::encode(share.id).unwrap();

    app.post(format!("/admin/shares/{id}/hold"))
        .acting_as(&admin)
        .await
        .assert_redirect();
    app.delete(format!("/admin/shares/{id}"))
        .acting_as(&admin)
        .await
        .assert_redirect();

    app.assert_database_missing("shares", json!({ "id": share.id })).await;
    let report = Report::query().first().await.unwrap().unwrap();
    assert!(report.resolved_at.is_some());

    app.delete(format!("/admin/reports/{}/resolution", report.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(Report::find_or_fail(report.id).await.unwrap().resolved_at.is_none());
}

#[laravel::test(app = reports_app)]
async fn admins_can_suspend_an_account_without_telling_its_owner(app: Application) {
    let mail = mail::fake();
    let admin = account("admin@example.com", true).await;
    let sender = account("sender@example.com", false).await;

    app.post(format!("/admin/accounts/{}/suspension", sender.id))
        .acting_as(&admin)
        .json(json!({ "notify": false }))
        .await
        .assert_redirect();

    assert!(User::find_or_fail(sender.id).await.unwrap().suspended_at.is_some());
    mail.assert_sent_times::<AccountSuspended>(0);
}
