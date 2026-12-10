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
        .equals("sending.needsUploadToken", false)
        .equals("sending.needsAccount", false);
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
        .missing("sending");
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
    assert!(policy.contains("font-src 'self';"), "{policy}");
}

fn branded_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("ZEROSHARE_BRAND_NAME", "Acme Files"),
            ("ZEROSHARE_BRAND_LOGO", "https://cdn.example.com/acme.svg"),
        ])
        .create()
}

#[laravel::test]
async fn pages_show_zeroshare_unless_the_operator_brands_them(app: Application) {
    app.get("/")
        .await
        .assert_inertia()
        .equals("brand", serde_json::Value::Null);
}

#[laravel::test(app = branded_app)]
async fn branded_pages_show_the_operators_logo_and_may_load_it(app: Application) {
    let response = app.get("/").await;
    let policy = response.headers()["content-security-policy"]
        .to_str()
        .unwrap()
        .to_owned();

    response
        .assert_inertia()
        .equals("brand.name", "Acme Files")
        .equals("brand.logo", "https://cdn.example.com/acme.svg");
    assert!(policy.contains("img-src 'self' data: https://gravatar.com"), "{policy}");
    assert!(policy.contains("https://cdn.example.com"), "{policy}");
}

fn accented_app() -> Application {
    app::testing::configure()
        .with_envs([("ZEROSHARE_ACCENT", "#4f46e5")])
        .create()
}

#[laravel::test(app = accented_app)]
async fn pages_use_the_operators_accent_color(app: Application) {
    app.get("/")
        .await
        .assert_see(":root{--color-accent:#4f46e5;--color-accent-content:#4f46e5;--color-accent-foreground:#ffffff}");
}

#[laravel::test]
async fn pages_keep_zeroshares_accent_unless_one_is_set(app: Application) {
    app.get("/").await.assert_dont_see("--color-accent:");
}

#[laravel::test]
async fn pages_come_in_the_browsers_language_at_their_address_in_it(app: Application) {
    app.get("/dropbox?from=link")
        .header("accept-language", "de-CH, de;q=0.9, en;q=0.5")
        .await
        .assert_redirect_to("/de/dropbox?from=link");
    let response = app.get("/de").header("accept-language", "en").await;

    response.assert_see("<html lang=\"de\">").assert_cookie("locale", "de");
    response
        .assert_inertia()
        .component("Send")
        .equals("locale", "de")
        .equals("localizedPath", "/");
    app.get("/")
        .header("accept-language", "pt-BR")
        .await
        .assert_ok()
        .assert_inertia()
        .equals("locale", "en");
}

#[laravel::test]
async fn the_language_people_pick_or_visit_wins_over_their_browsers(app: Application) {
    let picked = app.put("/locale").form([("locale", "it"), ("to", "/it/terms")]).await;
    picked.assert_redirect_to("/it/terms").assert_cookie("locale", "it");

    app.get("/terms")
        .header("accept-language", "fr")
        .with_cookies_from(&picked)
        .await
        .assert_redirect_to("/it/terms");
    let visited = app.get("/es/abuse").with_cookies_from(&picked).await;
    visited.assert_cookie("locale", "es");
    app.get("/abuse")
        .with_cookies_from(&visited)
        .await
        .assert_redirect_to("/es/abuse");
    // English pages have no prefix, so only the cookie leads back to them.
    let english = app.put("/locale").form([("locale", "en"), ("to", "/abuse")]).await;
    app.get("/abuse")
        .with_cookies_from(&english)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("locale", "en");
}

#[laravel::test]
async fn switching_languages_stays_on_this_site(app: Application) {
    app.put("/locale")
        .from("/")
        .form([("locale", "klingon"), ("to", "/")])
        .await
        .assert_redirect_back_with_errors(&["locale"]);
    for to in ["//evil.example", "/\\evil.example", "https://evil.example"] {
        app.put("/locale")
            .from("/")
            .form([("locale", "fr"), ("to", to)])
            .await
            .assert_redirect_back_with_errors(&["to"]);
    }
}

#[laravel::test]
async fn shared_links_keep_one_address_in_every_language(app: Application) {
    app.get("/s/nothing")
        .header("accept-language", "fr")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Receive")
        .equals("locale", "fr")
        .equals("localizedPath", serde_json::Value::Null);
    app.get("/fr/s/nothing").await.assert_not_found();
}

#[laravel::test]
async fn the_history_page_renders_what_the_browser_kept(app: Application) {
    app.get("/history")
        .await
        .assert_ok()
        .assert_inertia()
        .component("History");
}

#[laravel::test]
async fn guests_keep_their_history_where_they_may_send(app: Application) {
    app.get("/history")
        .await
        .assert_inertia()
        .component("History")
        .equals("history", true);
}

#[laravel::test]
async fn the_installer_suits_the_shell_that_asks(app: Application) {
    app.get("/install")
        .header("user-agent", "curl/8.7.1")
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/plain")
        .assert_header("vary", "user-agent")
        .assert_see("\"$install_dir/zs\"");
    app.get("/install")
        .header(
            "user-agent",
            "Mozilla/5.0 (Windows NT 10.0; Microsoft Windows 10.0.26100; en-US) PowerShell/7.5.0",
        )
        .await
        .assert_ok()
        .assert_header_contains("content-type", "text/plain")
        .assert_see("'zs.exe'");
}

#[laravel::test]
async fn the_privacy_policy_and_terms_are_in_french_or_else_in_english(app: Application) {
    let pages = [
        (
            "/fr/privacy",
            "privacy",
            "fr",
            "<h2>Ce que nous ne pouvons pas voir</h2>",
        ),
        ("/de/privacy", "privacy", "en", "<h2>What we can't see</h2>"),
        ("/fr/terms", "terms", "fr", "<h2>Ce qui est interdit</h2>"),
        ("/terms", "terms", "en", "<h2>What you may not do</h2>"),
    ];
    for (path, page, lang, heading) in pages {
        app.get(path)
            .await
            .assert_ok()
            .assert_inertia()
            .component("Legal")
            .equals("page", page)
            .equals("lang", lang)
            .satisfies("html", |html: String| {
                let says_french_prevails = html.contains("The French version is authoritative");
                html.contains(heading) && !html.contains("Shown at") && says_french_prevails == (lang == "en")
            });
    }
}
