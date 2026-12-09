use laravel::testing::prelude::*;

#[laravel::test]
async fn the_home_page_tells_the_web_client_the_limits(app: Application) {
    app.get("/")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Send")
        .has("maxSize")
        .has("maxExpiry")
        .equals("needsUploadToken", false);
}

#[laravel::test]
async fn a_share_page_does_not_reveal_whether_the_share_exists(app: Application) {
    app.get("/s/nothing")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Receive")
        .equals("id", "nothing");
}

#[laravel::test]
async fn dropbox_pages_render_without_revealing_whether_it_exists(app: Application) {
    app.get("/dropbox")
        .await
        .assert_ok()
        .assert_inertia()
        .component("CreateDropbox")
        .has("maxExpiry");
    app.get("/d/nothing")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Send")
        .equals("dropbox", "nothing")
        .equals("needsUploadToken", false);
    app.get("/d/nothing/files")
        .await
        .assert_ok()
        .assert_inertia()
        .component("DropboxFiles")
        .equals("id", "nothing");
}

#[laravel::test]
async fn pages_only_run_their_own_scripts(app: Application) {
    let response = app.get("/").await;
    let policy = response.headers()["content-security-policy"].to_str().unwrap();

    assert!(
        policy.starts_with("default-src 'none'; script-src 'self' 'nonce-"),
        "{policy}"
    );
    assert!(!policy.contains("unsafe-inline"), "{policy}");
    assert!(!policy.contains("'unsafe-eval'"), "{policy}");
}
