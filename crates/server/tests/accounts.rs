use app::mail::SignInLink;
use app::models::{ApiToken, Share, ShareStatus, User, share_id};
use std::cell::RefCell;

use laravel::auth::social::{self, Provider};
use laravel::mail;
use laravel::model::{create, update};
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use zeroshare_protocol::{CreatedShare, Token};

fn accounts_app() -> Application {
    app::testing::configure()
        .with_envs([
            ("ZEROSHARE_EMAIL_LINKS", "true"),
            ("INFOMANIAK_ENABLED", "true"),
            ("INFOMANIAK_CLIENT_ID", "client"),
            ("INFOMANIAK_CLIENT_SECRET", "secret"),
            ("ZEROSHARE_REQUIRE_ACCOUNT", "true"),
            ("ZEROSHARE_ALLOWED_EMAILS", "example.com, guest@example.org"),
            ("GOOGLE_ENABLED", "true"),
            ("GOOGLE_CLIENT_ID", "client"),
            ("GITHUB_CLIENT_ID", "client"),
            ("GITHUB_CLIENT_SECRET", "secret"),
            ("GOOGLE_CLIENT_SECRET", "secret"),
            ("GITLAB_ENABLED", "true"),
            ("GITLAB_URL", "https://git.example.com/"),
            ("GITLAB_CLIENT_ID", "client"),
            ("GITLAB_CLIENT_SECRET", "secret"),
            ("OIDC_1_NAME", "Okta"),
            ("OIDC_1_ICON", "data:image/png;base64,iVBORw0KGgo="),
            ("OIDC_1_AUTHORIZE_URL", "https://example.okta.com/oauth2/v1/authorize"),
            ("OIDC_1_TOKEN_URL", "https://example.okta.com/oauth2/v1/token"),
            ("OIDC_1_USERINFO_URL", "https://example.okta.com/oauth2/v1/userinfo"),
            ("OIDC_1_CLIENT_ID", "client"),
            ("OIDC_1_CLIENT_SECRET", "secret"),
            ("OIDC_1_SCOPES", "groups"),
            ("OIDC_1_REQUIRED_CLAIM", "groups=file-sharing"),
            ("OIDC_2_NAME", "Keycloak"),
            ("OIDC_2_AUTHORIZE_URL", "https://id.example.com/auth"),
            ("OIDC_2_TOKEN_URL", "https://id.example.com/token"),
            ("OIDC_2_USERINFO_URL", "https://id.example.com/userinfo"),
        ])
        .create()
}

async fn verified_user(email: &str) -> User {
    create!(User {
        name: "Taylor",
        email,
        email_verified_at: laravel::now(),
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

#[laravel::test]
async fn account_pages_do_not_exist_when_no_sign_in_method_is_set_up(app: Application) {
    app.get("/login").await.assert_not_found();
    app.get("/register").await.assert_not_found();
    app.get("/").await.assert_inertia().equals("accounts", false);
}

#[laravel::test(app = accounts_app)]
async fn sending_needs_an_account_when_the_operator_requires_one(app: Application) {
    app.post("/api/shares").json(new_share()).await.assert_unauthorized();
    app.get("/").await.assert_redirect_to("/login");
}

#[laravel::test(app = accounts_app)]
async fn sign_in_emails_and_errors_come_in_the_pages_language(app: Application) {
    let mail = mail::fake();
    app.post("/login")
        .header("accept-language", "es")
        .form(json!({ "email": "taylor@example.com" }))
        .await;
    mail.assert_sent_where::<SignInLink>(|email| email.subject() == "Inicia sesión en zeroshare");

    app.post("/login")
        .header("accept-language", "fr")
        .from("/login")
        .form([("email", "someone@elsewhere.test")])
        .await
        .assert_redirect_back_with_errors(&["email"])
        .assert_invalid_messages(&[("email", "Ce serveur n’accepte pas de compte pour cette adresse.")]);
}

#[laravel::test(app = accounts_app)]
async fn guests_sign_in_first_and_come_back_to_the_page_they_wanted(app: Application) {
    let mail = mail::fake();
    let visited = app.get("/dropbox").await;
    visited.assert_redirect_to("/login");

    let asked = app
        .post("/login")
        .with_cookies_from(&visited)
        .form(json!({ "email": "taylor@example.com" }))
        .await;
    let code = RefCell::new(String::new());
    mail.assert_sent_where::<SignInLink>(|email| {
        *code.borrow_mut() = email.mailable().code.clone();
        true
    });

    app.post("/login/code")
        .with_cookies_from(&asked)
        .form([("code", code.into_inner().as_str())])
        .await
        .assert_redirect_to("/dropbox");
}

#[laravel::test(app = accounts_app)]
async fn api_tokens_send_as_their_account(app: Application) -> laravel::Result<()> {
    let user = verified_user("taylor@example.com").await;
    let token = api_token(&user).await;

    let created = app
        .post("/api/shares")
        .token(token.expose())
        .json(new_share())
        .await
        .assert_created()
        .json();
    let created: CreatedShare = serde_json::from_value(created).unwrap();
    let share = Share::find_or_fail(share_id::decode(&created.id).unwrap()).await?;
    assert_eq!(share.user_id, Some(user.id));

    app.post("/api/shares")
        .token(Token::generate()?.expose())
        .json(new_share())
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test(app = accounts_app)]
async fn the_web_client_sends_with_the_pass_on_its_page(app: Application) {
    let user = verified_user("taylor@example.com").await;
    let pass = RefCell::new(String::new());
    app.get("/")
        .acting_as(&user)
        .await
        .assert_inertia()
        .satisfies("sending.pass", |given: String| {
            *pass.borrow_mut() = given;
            true
        });
    let pass = pass.into_inner();

    app.post("/api/shares")
        .token(&pass)
        .json(new_share())
        .await
        .assert_created();
}

#[laravel::test(app = accounts_app)]
async fn accounts_whose_address_is_no_longer_allowed_cannot_send(app: Application) {
    let user = verified_user("someone@elsewhere.com").await;
    let token = api_token(&user).await;

    app.post("/api/shares")
        .token(token.expose())
        .json(new_share())
        .await
        .assert_unauthorized();
}

/// Asks for a sign-in email, and gives the response, whose session expects the code, and the email's link and code.
async fn ask_for_sign_in(app: &Application, mail: &mail::MailFake, email: &str) -> (TestResponse, String, String) {
    let response = app.post("/login").form([("email", email)]).await;
    response.assert_redirect_to("/login/code");

    let sent = RefCell::new((String::new(), String::new()));
    mail.assert_sent_where::<SignInLink>(|email| {
        *sent.borrow_mut() = (email.mailable().url.clone(), email.mailable().code.clone());
        true
    });
    let (url, code) = sent.into_inner();
    let path = url[url.find("/login/link/").unwrap()..].to_owned();

    (response, path, code)
}

#[laravel::test(app = accounts_app)]
async fn people_sign_in_with_the_emailed_code_which_creates_their_account(app: Application) {
    let mail = mail::fake();
    let (asked, _, code) = ask_for_sign_in(&app, &mail, "Guest@Example.org").await;

    app.post("/login/code")
        .with_cookies_from(&asked)
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to("/")
        .assert_authenticated()
        .assert_cookie("last_sign_in", "email");
    app.assert_database_has("users", json!({ "email": "guest@example.org" }))
        .await;
    app.assert_database_missing(
        "users",
        json!({ "email": "guest@example.org", "email_verified_at": null }),
    )
    .await;
}

#[laravel::test(app = accounts_app)]
async fn codes_stop_working_after_a_few_wrong_guesses(app: Application) {
    let mail = mail::fake();
    let (asked, _, code) = ask_for_sign_in(&app, &mail, "taylor@example.com").await;
    let wrong = if code == "000000" { "111111" } else { "000000" };

    for _ in 0..5 {
        app.post("/login/code")
            .from("/login/code")
            .with_cookies_from(&asked)
            .form([("code", wrong)])
            .await
            .assert_redirect_back_with_errors(&["code"]);
    }
    app.post("/login/code")
        .from("/login/code")
        .with_cookies_from(&asked)
        .form([("code", code.as_str())])
        .await
        .assert_redirect_back_with_errors(&["code"])
        .assert_guest();
}

#[laravel::test(app = accounts_app)]
async fn sign_in_links_ask_first_and_work_once(app: Application) {
    let mail = mail::fake();
    let (_, link, _) = ask_for_sign_in(&app, &mail, "taylor@example.com").await;

    app.get(&link)
        .await
        .assert_ok()
        .assert_inertia()
        .component("auth/ConfirmSignIn")
        .equals("email", "taylor@example.com");
    app.assert_database_missing("users", json!({ "email": "taylor@example.com" }))
        .await;

    app.post(&link).await.assert_redirect_to("/").assert_authenticated();
    app.post(&link).await.assert_redirect_to("/login").assert_guest();
}

#[laravel::test(app = accounts_app)]
async fn addresses_that_are_not_allowed_get_no_email(app: Application) {
    let mail = mail::fake();

    app.post("/login")
        .from("/login")
        .form([("email", "mallory@elsewhere.com")])
        .await
        .assert_redirect_back_with_errors(&["email"]);
    mail.assert_nothing_sent();
}

#[laravel::test(app = accounts_app)]
async fn infomaniak_signs_in_at_its_own_urls(app: Application) {
    let response = app.get("/auth/infomaniak/redirect").await;
    let location = response.headers()["location"].to_str().unwrap();

    assert!(
        location.starts_with("https://login.infomaniak.com/authorize?"),
        "{location}"
    );
}

#[laravel::test(app = accounts_app)]
async fn gitlab_signs_in_at_the_configured_server(app: Application) {
    let response = app.get("/auth/gitlab/redirect").await;
    let location = response.headers()["location"].to_str().unwrap();

    assert!(
        location.starts_with("https://git.example.com/oauth/authorize?"),
        "{location}"
    );
}

#[laravel::test(app = accounts_app)]
async fn numbered_openid_connect_providers_are_offered_once_their_client_is_set(app: Application) {
    app.get("/login")
        .await
        .assert_inertia()
        .satisfies("providers", |providers: Vec<serde_json::Value>| {
            let ids: Vec<&str> = providers
                .iter()
                .filter_map(|provider| provider["id"].as_str())
                .collect();
            ids == ["google", "gitlab", "infomaniak", "oidc-1"]
                && providers[3]["name"] == "Okta"
                && providers[3]["icon"] == "data:image/png;base64,iVBORw0KGgo="
                && providers[0]["icon"].is_null()
        });

    let response = app.get("/auth/oidc-1/redirect").await;
    let location = response.headers()["location"].to_str().unwrap();
    assert!(
        location.starts_with("https://example.okta.com/oauth2/v1/authorize?"),
        "{location}"
    );

    app.get("/auth/oidc-2/redirect").await.assert_not_found();
}

#[laravel::test(app = accounts_app)]
async fn a_provider_can_require_a_claim_such_as_a_group(app: Application) {
    let location = app.get("/auth/oidc-1/redirect").await.headers()["location"]
        .to_str()
        .unwrap()
        .to_owned();
    assert!(location.contains("scope=openid+profile+email+groups"), "{location}");

    let outsider = social::User::fake("okta-1")
        .verified_email("taylor@example.com")
        .raw(serde_json::json!({ "groups": ["staff"] }));
    let _social = social::fake().with("oidc-1", outsider);
    let refused = app.get("/auth/oidc-1/callback").await;
    refused.assert_redirect_to("/login");
    app.get("/login")
        .with_cookies_from(&refused)
        .await
        .assert_inertia()
        .flash(
            "flux:toast",
            json!({
                "text": "Your Okta account isn't allowed to sign in here. Ask this server's operator if you think it should be.",
                "variant": "danger",
            }),
        );
    app.assert_database_missing("users", json!({ "email": "taylor@example.com" }))
        .await;

    let member = social::User::fake("okta-1")
        .verified_email("taylor@example.com")
        .raw(serde_json::json!({ "groups": ["staff", "file-sharing"] }));
    let _social = social::fake().with("oidc-1", member);
    app.get("/auth/oidc-1/callback").await.assert_redirect_to("/");
    app.assert_database_has("users", json!({ "email": "taylor@example.com" }))
        .await;
}

#[laravel::test(app = accounts_app)]
async fn people_sign_in_with_google_when_their_address_is_allowed(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-1")
            .name("Taylor")
            .verified_email("taylor@example.com"),
    );

    app.get("/auth/google/callback").await.assert_redirect_to("/");
    app.assert_database_has(
        "users",
        json!({ "email": "taylor@example.com", "provider_id": "google-1" }),
    )
    .await;
}

#[laravel::test(app = accounts_app)]
async fn pages_show_the_providers_picture_or_else_gravatar(app: Application) {
    let picture = "https://lh3.googleusercontent.com/a/taylor=s96-c";
    let mut profile: social::User = social::User::fake("google-3")
        .verified_email("taylor@example.com")
        .into();
    profile.avatar = Some(picture.to_owned());
    let _social = social::fake().with(Provider::GOOGLE, profile);

    let signed_in = app.get("/auth/google/callback").await;
    app.get("/")
        .with_cookies_from(&signed_in)
        .await
        .assert_inertia()
        .equals("user.avatar", picture);

    let other = verified_user("other@example.com").await;
    app.get("/")
        .acting_as(&other)
        .await
        .assert_inertia()
        .satisfies("user.avatar", |avatar: String| {
            avatar.starts_with("https://gravatar.com/avatar/")
        });
}

#[laravel::test(app = accounts_app)]
async fn google_cannot_create_accounts_for_other_addresses(app: Application) {
    let _social = social::fake().with(
        Provider::GOOGLE,
        social::User::fake("google-2").verified_email("mallory@elsewhere.com"),
    );

    app.get("/auth/google/callback")
        .await
        .assert_redirect_to("/login")
        .assert_guest();
    app.assert_database_missing("users", json!({ "email": "mallory@elsewhere.com" }))
        .await;
}

#[laravel::test(app = accounts_app)]
async fn providers_that_are_switched_off_do_not_exist(app: Application) {
    app.get("/auth/github/redirect").await.assert_not_found();
    app.get("/auth/microsoft/redirect").await.assert_not_found();
}

#[laravel::test(app = accounts_app)]
async fn the_account_page_lists_only_the_accounts_own_tokens(app: Application) {
    let user = verified_user("taylor@example.com").await;
    let other = verified_user("other@example.com").await;
    api_token(&other).await;

    app.get("/account")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Account")
        .has_count("tokens", 0);
    app.get("/account")
        .acting_as(&other)
        .await
        .assert_inertia()
        .has_count("tokens", 1);
}

#[laravel::test(app = accounts_app)]
async fn deleting_an_account_needs_its_address_and_deletes_what_it_sent(app: Application) {
    let user = verified_user("taylor@example.com").await;
    let token = api_token(&user).await;
    app.post("/api/shares")
        .token(token.expose())
        .json(new_share())
        .await
        .assert_created();

    app.delete("/account")
        .from("/account")
        .acting_as(&user)
        .form([("email", "someone@example.com")])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    app.delete("/account")
        .acting_as(&user)
        .form([("email", "Taylor@example.com")])
        .await
        .assert_redirect_to("/");

    app.assert_database_missing("users", json!({ "id": user.id })).await;
    app.assert_database_missing("shares", json!({ "user_id": user.id }))
        .await;
    app.assert_database_missing("api_tokens", json!({ "user_id": user.id }))
        .await;
}

/// Sends a share with the account's API token, and finishes its upload.
async fn sent_share(app: &Application, user: &User) -> laravel::Result<String> {
    let token = api_token(user).await;
    let created = app
        .post("/api/shares")
        .token(token.expose())
        .json(new_share())
        .await
        .assert_created()
        .json();
    let created: CreatedShare = serde_json::from_value(created).unwrap();
    let mut share = Share::find_or_fail(share_id::decode(&created.id).unwrap()).await?;
    update!(share {
        status: ShareStatus::Ready
    })
    .await?;

    Ok(created.id)
}

#[laravel::test(app = accounts_app)]
async fn history_adds_what_the_account_sent_from_anywhere(app: Application) -> laravel::Result<()> {
    let user = verified_user("taylor@example.com").await;
    let other = verified_user("other@example.com").await;
    let id = sent_share(&app, &user).await?;
    sent_share(&app, &other).await?;

    app.get("/history")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("shares", 1)
        .equals("shares.0.id", &id);

    Ok(())
}

#[laravel::test(app = accounts_app)]
async fn accounts_delete_only_what_they_sent(app: Application) -> laravel::Result<()> {
    let user = verified_user("taylor@example.com").await;
    let other = verified_user("other@example.com").await;
    let id = sent_share(&app, &user).await?;

    app.delete(format!("/account/shares/{id}"))
        .acting_as(&other)
        .await
        .assert_not_found();
    // Pages send no referrer, so the last page seen, here the share's, mustn't be where this goes.
    app.get(format!("/s/{id}")).acting_as(&user).await.assert_ok();
    app.delete(format!("/account/shares/{id}"))
        .acting_as(&user)
        .await
        .assert_redirect_to("/history");
    app.get("/history")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("shares", 0);

    Ok(())
}

#[laravel::test(app = accounts_app)]
async fn accounts_find_their_shares_by_title(app: Application) -> laravel::Result<()> {
    let user = verified_user("taylor@example.com").await;
    let token = api_token(&user).await;
    let mut share = new_share();
    share["title"] = json!("  Contract  ");
    app.post("/api/shares")
        .token(token.expose())
        .json(share.clone())
        .await
        .assert_created();
    let titled = Share::query()
        .filter(Share::user_id.eq(user.id))
        .first()
        .await?
        .unwrap();
    assert_eq!(titled.title.as_deref(), Some("Contract"));

    share["title"] = json!("x".repeat(101));
    app.post("/api/shares")
        .token(token.expose())
        .json(share)
        .await
        .assert_unprocessable();

    Ok(())
}

#[laravel::test(app = accounts_app)]
async fn accounts_find_their_dropboxes_by_title(app: Application) -> laravel::Result<()> {
    let user = verified_user("taylor@example.com").await;
    let token = api_token(&user).await;
    let (owner, upload) = (Token::generate()?, Token::generate()?);
    app.post("/api/dropboxes")
        .token(token.expose())
        .json(json!({
            "public_key": "pDszy1Jye7mhPnAz6x-fiE5D6_n_rp7FZfHwQd-ITzI",
            "upload_hash": upload.hash(),
            "owner_hash": owner.hash(),
            "expires_in": 3600,
            "title": " Tax papers ",
        }))
        .await
        .assert_created();

    app.get("/account")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("dropboxes.0.title", "Tax papers");

    Ok(())
}

#[laravel::test(app = accounts_app)]
async fn clearing_history_keeps_the_files(app: Application) -> laravel::Result<()> {
    let user = verified_user("taylor@example.com").await;
    let id = sent_share(&app, &user).await?;

    app.delete("/account/history")
        .from("/history")
        .acting_as(&user)
        .await
        .assert_redirect_to("/history");

    app.get("/history")
        .acting_as(&user)
        .await
        .assert_inertia()
        .has_count("shares", 0);
    let share = Share::find_or_fail(share_id::decode(&id).unwrap()).await?;
    assert!(share.is_available());
    assert!(share.cleared_at.is_some());

    Ok(())
}

#[laravel::test(app = accounts_app)]
async fn history_is_for_accounts(app: Application) -> laravel::Result<()> {
    let user = verified_user("taylor@example.com").await;

    app.get("/history").await.assert_redirect_to("/login");
    app.get("/login").await.assert_inertia().equals("history", false);
    app.get("/history")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("history", true);

    Ok(())
}

#[laravel::test(app = accounts_app)]
async fn the_login_page_points_out_the_way_this_browser_last_signed_in(app: Application) {
    app.get("/login").await.assert_inertia().equals("lastUsed", json!(null));
    app.get("/login")
        .cookie("last_sign_in", "google")
        .await
        .assert_inertia()
        .equals("lastUsed", "google");

    // A way that's no longer on offer isn't pointed out.
    app.get("/login")
        .cookie("last_sign_in", "facebook")
        .await
        .assert_inertia()
        .equals("lastUsed", json!(null));
}

/// Starts `zs login` as the command-line client does, and returns its token and code.
async fn start_cli_login(app: &Application) -> (Token, String) {
    let token = Token::generate().unwrap();
    let login = app
        .post("/api/cli-logins")
        .json(json!({ "token_hash": token.hash(), "name": "zs on laptop" }))
        .await
        .assert_created()
        .json();
    let login: zeroshare_protocol::CliLogin = serde_json::from_value(login).unwrap();
    assert!(
        login.url.ends_with(&format!("/cli/login?code={}", login.code)),
        "{}",
        login.url
    );

    (token, login.code)
}

#[laravel::test(app = accounts_app)]
async fn the_cli_signs_in_once_its_code_is_approved(app: Application) -> laravel::Result<()> {
    let user = verified_user("taylor@example.com").await;
    let (token, code) = start_cli_login(&app).await;
    app.get("/api/cli-logins/current")
        .token(token.expose())
        .await
        .assert_status(202);

    app.get(format!("/cli/login?code={code}"))
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("CliLogin")
        .equals("name", "zs on laptop");
    app.post("/cli/login")
        .acting_as(&user)
        .form([("code", code.to_lowercase().replace('-', ""))])
        .await
        .assert_redirect_to("/cli/login");

    app.get("/api/cli-logins/current")
        .token(token.expose())
        .await
        .assert_ok()
        .assert_json(json!({ "email": "taylor@example.com" }));
    app.post("/api/shares")
        .token(token.expose())
        .json(new_share())
        .await
        .assert_created();
    app.assert_database_missing("cli_logins", json!({ "code": code })).await;

    Ok(())
}

#[laravel::test(app = accounts_app)]
async fn approving_the_cli_needs_a_waiting_code_and_a_signed_in_account(app: Application) {
    let user = verified_user("taylor@example.com").await;
    let (token, code) = start_cli_login(&app).await;

    app.get(format!("/cli/login?code={code}"))
        .await
        .assert_redirect_to("/login");
    app.post("/cli/login")
        .from("/cli/login")
        .acting_as(&user)
        .form([("code", "BBBB-BBBB")])
        .await
        .assert_redirect_back_with_errors(&["code"]);
    app.get("/api/cli-logins/current")
        .token(token.expose())
        .await
        .assert_status(202);

    app.travel(11.minutes());
    app.post("/cli/login")
        .from("/cli/login")
        .acting_as(&user)
        .form([("code", code)])
        .await
        .assert_redirect_back_with_errors(&["code"]);
    app.get("/api/cli-logins/current")
        .token(token.expose())
        .await
        .assert_not_found();
    app.assert_database_empty("api_tokens").await;
}

#[laravel::test(app = accounts_app)]
async fn the_cli_revokes_its_own_token_when_signing_out(app: Application) {
    let user = verified_user("taylor@example.com").await;
    let token = api_token(&user).await;

    app.delete("/api/tokens/current")
        .token(token.expose())
        .await
        .assert_no_content();
    app.delete("/api/tokens/current")
        .token(token.expose())
        .await
        .assert_unauthorized();
    app.assert_database_empty("api_tokens").await;
}

#[laravel::test]
async fn servers_without_accounts_have_no_cli_login(app: Application) {
    app.post("/api/cli-logins")
        .json(json!({ "token_hash": Token::generate().unwrap().hash(), "name": "zs" }))
        .await
        .assert_not_found();
}
