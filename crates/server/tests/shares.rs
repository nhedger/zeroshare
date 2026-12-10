//! These tests upload to the real bucket from `compose.yaml`.

use app::models::{Share, share_id};
use app::services::ObjectStore;
use app::shares;
use laravel::model::update;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use zeroshare_protocol::{CreatedShare, Download, SignedPart, Token};

const CONTENT: &[u8] = b"pretend this is ciphertext";

struct Upload {
    id: String,
    object_key: String,
    owner: Token,
    access: Token,
}

impl Upload {
    async fn start(app: &Application, max_downloads: Option<u32>) -> Self {
        let (owner, access) = (Token::generate().unwrap(), Token::generate().unwrap());
        let created = app
            .post("/api/shares")
            .json(new_share(&owner, &access, max_downloads))
            .await
            .assert_created()
            .json();
        let created: CreatedShare = serde_json::from_value(created).unwrap();

        Self {
            object_key: Share::find_or_fail(share_id::decode(&created.id).unwrap())
                .await
                .unwrap()
                .object_key,
            id: created.id,
            owner,
            access,
        }
    }

    async fn finished(app: &Application, max_downloads: Option<u32>) -> Self {
        let upload = Self::start(app, max_downloads).await;
        let response = put(&upload.part_url(app).await, CONTENT).await;
        assert!(response.status().is_success(), "{}", response.status());
        let etag = response.headers()["etag"].to_str().unwrap().to_owned();

        app.post(upload.path("/completion"))
            .token(upload.owner.expose())
            .json(json!({ "parts": [{ "number": 1, "etag": etag }] }))
            .await
            .assert_no_content();

        upload
    }

    async fn part_url(&self, app: &Application) -> String {
        let parts = app
            .post(self.path("/parts"))
            .token(self.owner.expose())
            .json(json!({ "numbers": [1] }))
            .await
            .assert_ok()
            .json();
        let parts: Vec<SignedPart> = serde_json::from_value(parts).unwrap();

        parts[0].url.clone()
    }

    async fn request_download(&self, app: &Application, body: serde_json::Value) -> TestResponse {
        app.post(self.path("/downloads"))
            .token(self.access.expose())
            .json(body)
            .await
    }

    async fn download(&self, app: &Application, body: serde_json::Value) -> Download {
        let download = self.request_download(app, body).await.assert_ok().json();
        serde_json::from_value(download).unwrap()
    }

    fn path(&self, suffix: &str) -> String {
        format!("/api/shares/{}{suffix}", self.id)
    }

    async fn stored_size(&self, app: &Application) -> Option<i64> {
        let store = app.resolve::<ObjectStore>().await;
        store.size(&self.object_key).await.unwrap()
    }
}

fn new_share(owner: &Token, access: &Token, max_downloads: Option<u32>) -> serde_json::Value {
    json!({
        "manifest": "c2VhbGVk",
        "size": CONTENT.len(),
        "access_hash": access.hash(),
        "owner_hash": owner.hash(),
        "expires_in": 3600,
        "max_downloads": max_downloads,
    })
}

async fn put(url: &str, body: &'static [u8]) -> reqwest::Response {
    reqwest::Client::new().put(url).body(body).send().await.unwrap()
}

#[laravel::test]
async fn a_finished_upload_can_be_downloaded(app: Application) {
    let upload = Upload::finished(&app, None).await;

    app.get(upload.path(""))
        .token(upload.access.expose())
        .await
        .assert_ok()
        .assert_json(json!({ "manifest": "c2VhbGVk", "size": CONTENT.len(), "downloads_left": null }));

    let download = app
        .post(upload.path("/downloads"))
        .token(upload.access.expose())
        .await
        .assert_ok()
        .json();
    let download: Download = serde_json::from_value(download).unwrap();
    let content = reqwest::get(download.url).await.unwrap().bytes().await.unwrap();
    assert_eq!(content, CONTENT);
}

#[laravel::test]
async fn part_urls_only_accept_the_declared_size(app: Application) {
    let upload = Upload::start(&app, None).await;

    let response = put(
        &upload.part_url(&app).await,
        b"pretend this is ciphertext, and then some",
    )
    .await;

    assert_eq!(response.status(), 403);
}

#[laravel::test]
async fn an_unfinished_upload_cannot_be_downloaded(app: Application) {
    let upload = Upload::start(&app, None).await;

    app.get(upload.path(""))
        .token(upload.access.expose())
        .await
        .assert_not_found();
    app.post(upload.path("/downloads"))
        .token(upload.access.expose())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn each_token_only_grants_its_own_role(app: Application) {
    let upload = Upload::finished(&app, None).await;

    app.get(upload.path("")).await.assert_not_found();
    app.get(upload.path(""))
        .token(upload.owner.expose())
        .await
        .assert_not_found();
    app.delete(upload.path(""))
        .token(upload.access.expose())
        .await
        .assert_not_found();
    app.post(upload.path("/parts"))
        .token(upload.access.expose())
        .json(json!({ "numbers": [1] }))
        .await
        .assert_not_found();
}

#[laravel::test]
async fn downloads_stop_at_the_limit(app: Application) {
    let upload = Upload::finished(&app, Some(1)).await;

    app.post(upload.path("/downloads"))
        .token(upload.access.expose())
        .await
        .assert_ok();
    app.post(upload.path("/downloads"))
        .token(upload.access.expose())
        .await
        .assert_not_found();
}

#[laravel::test]
async fn a_range_link_only_opens_its_range(app: Application) {
    let upload = Upload::finished(&app, None).await;
    let download = upload
        .download(&app, json!({ "range": { "start": 2, "end": 5 } }))
        .await;

    let client = reqwest::Client::new();
    let fetch = |range: Option<&'static str>| {
        let mut request = client.get(&download.url);
        if let Some(range) = range {
            request = request.header("range", range);
        }
        async move { request.send().await.unwrap() }
    };
    let response = fetch(Some("bytes=2-4")).await;
    assert_eq!(response.status(), 206);
    assert_eq!(response.bytes().await.unwrap(), CONTENT[2..5]);
    for other in [Some("bytes=0-4"), Some("bytes=2-"), None] {
        assert_eq!(fetch(other).await.status(), 403, "{other:?}");
    }
}

#[laravel::test]
async fn ranges_count_against_the_limit_in_bytes(app: Application) {
    let upload = Upload::finished(&app, Some(1)).await;
    let size = CONTENT.len() as u64;

    let download = upload
        .download(&app, json!({ "range": { "start": 0, "end": 10 } }))
        .await;
    assert_eq!(download.bytes_left, Some(size - 10));
    app.get(upload.path(""))
        .token(upload.access.expose())
        .await
        .assert_ok()
        .assert_json(json!({ "downloads_left": 0, "bytes_left": size - 10 }));

    // Everything at once is more than what's left, but the rest isn't.
    upload.request_download(&app, json!({})).await.assert_status(409);
    let download = upload
        .download(&app, json!({ "range": { "start": 10, "end": size } }))
        .await;
    assert_eq!(download.bytes_left, Some(0));
    upload.request_download(&app, json!({})).await.assert_not_found();
}

#[laravel::test]
async fn a_visit_only_counts_what_it_has_not_received(app: Application) {
    let upload = Upload::finished(&app, Some(1)).await;
    let size = CONTENT.len() as u64;
    let visit = |range: serde_json::Value| json!({ "range": range, "visit": "a-visit" });

    // Two files that share bytes, then the same file again, as when a download resumes.
    upload.download(&app, visit(json!({ "start": 0, "end": 10 }))).await;
    let download = upload.download(&app, visit(json!({ "start": 5, "end": 15 }))).await;
    assert_eq!(download.bytes_left, Some(size - 15));
    let download = upload.download(&app, visit(json!({ "start": 0, "end": 15 }))).await;
    assert_eq!(download.bytes_left, Some(size - 15));

    // Everything is only charged for the rest, but another visit pays in full.
    let download = upload.download(&app, json!({ "visit": "a-visit" })).await;
    assert_eq!(download.bytes_left, Some(0));
    let share = Share::find_or_fail(share_id::decode(&upload.id).unwrap())
        .await
        .unwrap();
    assert_eq!(share.downloaded_bytes, size as i64);
}

#[laravel::test]
async fn ranges_stay_within_the_content(app: Application) {
    let upload = Upload::finished(&app, None).await;
    let size = CONTENT.len();

    for range in [json!({ "start": 3, "end": 3 }), json!({ "start": 0, "end": size + 1 })] {
        upload
            .request_download(&app, json!({ "range": range }))
            .await
            .assert_status(422);
    }
}

#[laravel::test]
async fn owners_can_delete_a_share_and_its_content(app: Application) {
    let upload = Upload::finished(&app, None).await;
    assert!(upload.stored_size(&app).await.is_some());

    app.delete(upload.path(""))
        .token(upload.owner.expose())
        .await
        .assert_no_content();

    assert_eq!(upload.stored_size(&app).await, None);
    app.assert_database_empty("shares").await;
}

#[laravel::test]
async fn expired_shares_keep_their_files_until_started_downloads_can_finish(app: Application) -> laravel::Result<()> {
    let upload = Upload::finished(&app, None).await;

    // Started a minute before the share expires, the download gets a URL that outlives it.
    app.travel(59.minutes());
    let download = app
        .post(upload.path("/downloads"))
        .token(upload.access.expose())
        .await
        .assert_ok()
        .json();
    let download: Download = serde_json::from_value(download).unwrap();
    assert!(download.url.contains("X-Amz-Expires=21600"), "{}", download.url);

    // Once it expires, no new download starts, but the files stay while that URL works.
    app.travel(2.hours());
    app.get(upload.path(""))
        .token(upload.access.expose())
        .await
        .assert_not_found();
    shares::prune().await?;
    assert_eq!(upload.stored_size(&app).await, Some(i64::try_from(CONTENT.len())?));

    app.travel(5.hours());
    shares::prune().await?;
    assert_eq!(upload.stored_size(&app).await, None);
    app.assert_database_empty("shares").await;

    Ok(())
}

#[laravel::test]
async fn shares_beyond_the_limits_are_rejected(app: Application) {
    let token = Token::generate().unwrap();

    for (field, value) in [
        ("size", json!(u64::MAX)),
        ("expires_in", json!(u64::MAX)),
        ("manifest", json!("not base64!")),
        ("access_hash", json!("short")),
        ("max_downloads", json!(0)),
    ] {
        let mut share = new_share(&token, &token, None);
        share[field] = value;
        app.post("/api/shares").json(share).await.assert_unprocessable();
    }
    app.assert_database_empty("shares").await;
}

#[laravel::test]
async fn guests_may_title_their_shares(app: Application) {
    let (owner, access) = (Token::generate().unwrap(), Token::generate().unwrap());
    let mut share = new_share(&owner, &access, None);
    share["title"] = json!(" Contract ");
    let created = app.post("/api/shares").json(share).await.assert_created().json();
    let created: CreatedShare = serde_json::from_value(created).unwrap();

    let share = Share::find_or_fail(share_id::decode(&created.id).unwrap())
        .await
        .unwrap();
    assert_eq!(share.title.as_deref(), Some("Contract"));
}

#[laravel::test]
async fn recipients_see_the_title(app: Application) {
    let upload = Upload::finished(&app, None).await;
    app.get(upload.path(""))
        .token(upload.access.expose())
        .await
        .assert_json_missing_path("title");

    let id = share_id::decode(&upload.id).unwrap();
    update!(Share::query().filter(Share::id.eq(id)) { title: Some("Contract") })
        .await
        .unwrap();
    app.get(upload.path(""))
        .token(upload.access.expose())
        .await
        .assert_json(json!({ "title": "Contract" }));
}
