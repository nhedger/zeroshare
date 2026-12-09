use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    account, account_dropboxes, account_history, account_shares, api_tokens, cli_approvals, dropbox_pages, history,
    locale, sessions, share_pages, sign_in_codes, sign_in_links, social_logins,
};
use crate::http::middleware::{accounts_enabled, email_links_enabled, signed_in_if_required};

pub fn routes(route: &mut Router) {
    route.get("/", share_pages::create);
    route.get("/s/{id}", share_pages::show);
    route.get("/dropbox", dropbox_pages::create);
    route.get("/d/{id}", dropbox_pages::show);
    route.get("/d/{id}/files", dropbox_pages::files);
    route.get("/history", history::show).middleware(signed_in_if_required);
    route.put("/locale", locale::update);
    // As plain text, which `irm | iex` runs; PowerShell may take an unknown type for bytes.
    route.get("/install.sh", async || {
        include_str!("../../resources/install/install.sh")
    });
    route.get("/install.ps1", async || {
        include_str!("../../resources/install/install.ps1")
    });

    route.middleware(accounts_enabled).group(accounts);

    route.fallback(async || laravel::abort(404));
}

fn accounts(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route
            .get("/auth/{provider}/redirect", social_logins::create)
            .middleware(Throttle::per_minute(20).bucket("sso"));
        route
            .get("/auth/{provider}/callback", social_logins::show)
            .middleware(Throttle::per_minute(20).bucket("sso"));

        route.middleware(email_links_enabled).group(|route| {
            route
                .post("/login", sessions::store)
                .middleware(Throttle::per_minute(5).bucket("sign-in-email"));
            route.get("/login/code", sign_in_codes::create);
            route
                .post("/login/code", sign_in_codes::store)
                .middleware(Throttle::per_minute(10).bucket("sign-in-code"));
            route.get("/login/link/{token}", sign_in_links::show);
            route
                .post("/login/link/{token}", sign_in_links::store)
                .middleware(Throttle::per_minute(10).bucket("sign-in-link"));
        });
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/account", account::show);
        route.put("/account", account::update);
        route.delete("/account", account::destroy);
        route.post("/account/tokens", api_tokens::store);
        route.delete("/account/tokens/{id}", api_tokens::destroy);
        route.get("/cli/login", cli_approvals::create);
        route
            .post("/cli/login", cli_approvals::store)
            .middleware(Throttle::per_minute(10).bucket("cli-approval"));
        route.delete("/account/history", account_history::destroy);
        route.delete("/account/shares/{id}", account_shares::destroy);
        route.delete("/account/dropboxes/{id}", account_dropboxes::destroy);
    });
}
