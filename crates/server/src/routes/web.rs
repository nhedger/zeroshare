use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{
    account, account_dropboxes, account_history, account_shares, admin_accounts, admin_overview,
    admin_report_resolutions, admin_reports, admin_share_holds, admin_shares, admin_suspensions, api_tokens,
    cli_approvals, dropbox_pages, history, install_script, locale, privacy, report_pages, sessions, share_pages,
    sign_in_codes, sign_in_links, social_logins, terms,
};
use crate::http::middleware::{
    accounts_enabled, admins_only, email_links_enabled, not_suspended, signed_in_if_required,
};

pub fn routes(route: &mut Router) {
    route.get("/", share_pages::create);
    route.get("/s/{id}", share_pages::show);
    route.get("/dropbox", dropbox_pages::create);
    route.get("/d/{id}", dropbox_pages::show);
    route.get("/d/{id}/files", dropbox_pages::files);
    route.get("/history", history::show).middleware(signed_in_if_required);
    route.put("/locale", locale::update);
    route.get("/install", install_script::show);
    route.get("/privacy", privacy::show);
    route.get("/terms", terms::show);
    route.get("/abuse", report_pages::create);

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

    route.middleware((Authenticate, not_suspended)).group(|route| {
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

        route.middleware(admins_only).group(|route| {
            route.get("/admin", admin_overview::show);
            route.get("/admin/accounts", admin_accounts::index);
            route.get("/admin/accounts/{id}", admin_accounts::show);
            route.delete("/admin/accounts/{id}", admin_accounts::destroy);
            route.post("/admin/accounts/{id}/suspension", admin_suspensions::store);
            route.delete("/admin/accounts/{id}/suspension", admin_suspensions::destroy);
            route.get("/admin/reports", admin_reports::index);
            route.post("/admin/reports/{id}/resolution", admin_report_resolutions::store);
            route.delete("/admin/reports/{id}/resolution", admin_report_resolutions::destroy);
            route.post("/admin/shares/{id}/hold", admin_share_holds::store);
            route.delete("/admin/shares/{id}/hold", admin_share_holds::destroy);
            route.delete("/admin/shares/{id}", admin_shares::destroy);
        });
    });
}
