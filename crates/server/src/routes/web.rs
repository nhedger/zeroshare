use laravel::auth::{Auth, Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::admin_accounts::Search;
use crate::http::handlers::admin_shares::Search as ShareSearch;
use crate::http::handlers::cli_approvals::Waiting;
use crate::http::handlers::{
    account, account_dropboxes, account_history, account_shares, admin_accounts, admin_overview,
    admin_report_resolutions, admin_reports, admin_share_holds, admin_shares, admin_suspensions, api_tokens,
    cli_approvals, dropbox_pages, history, install_script, locale, privacy, report_pages, sessions, share_pages,
    sign_in_codes, sign_in_links, social_logins, terms,
};
use crate::http::middleware::{
    accounts_enabled, admins_only, email_links_enabled, localized, not_suspended, signed_in_if_required,
};
use crate::locale::Locale;
use crate::models::User;

pub fn routes(route: &mut Router) {
    route.middleware(localized).group(pages::<0>);
    route.prefix(prefix(Locale::Fr)).middleware(localized).group(pages::<1>);
    route.prefix(prefix(Locale::De)).middleware(localized).group(pages::<2>);
    route.prefix(prefix(Locale::Es)).middleware(localized).group(pages::<3>);
    route.prefix(prefix(Locale::It)).middleware(localized).group(pages::<4>);

    // People share these, so they keep one address and show in each visitor's own language.
    route.get("/s/{id}", share_pages::show);
    route.get("/d/{id}", dropbox_pages::show);
    route.get("/d/{id}/files", dropbox_pages::files);

    route.put("/locale", locale::update);
    route.get("/install", install_script::show);

    route.middleware(accounts_enabled).group(accounts);

    route.fallback(async || laravel::abort(404));
}

fn prefix(locale: Locale) -> &'static str {
    locale.prefix().expect("only English pages have no prefix")
}

/// Registers a page at one of its addresses. Laravel finds pages by their handler, as it does the
/// login page or a redirect's target, so a handler may handle only one route: the other addresses,
/// `ADDRESS` 1 and up, get handlers of their own, which call it.
macro_rules! page {
    ($route:ident, $uri:literal, $handler:path, |$($arg:ident: $ty:ty),*|) => {
        if ADDRESS == 0 {
            $route.get($uri, $handler)
        } else {
            $route.get($uri, async |$($arg: $ty),*| $handler($($arg),*).await)
        }
    };
}

/// The pages with an address in each language: `ADDRESS` 0 for English, and 1 and up for the others.
fn pages<const ADDRESS: u8>(route: &mut Router) {
    page!(route, "/", share_pages::create, |auth: Auth<User>, session: Session|);
    page!(route, "/dropbox", dropbox_pages::create, |auth: Auth<User>, session: Session|);
    page!(route, "/history", history::show, |auth: Auth<User>|).middleware(signed_in_if_required);
    page!(route, "/privacy", privacy::show, | |);
    page!(route, "/terms", terms::show, | |);
    page!(route, "/abuse", report_pages::create, | |);

    route.middleware(accounts_enabled).group(|route| {
        route.middleware(RedirectIfAuthenticated).group(|route| {
            page!(route, "/login", sessions::create, |request: Request|);
            route.middleware(email_links_enabled).group(|route| {
                page!(route, "/login/code", sign_in_codes::create, |session: Session|);
            });
        });
        route.middleware((Authenticate, not_suspended)).group(|route| {
            page!(route, "/account", account::show, |user: Authenticated<User>|);
            page!(route, "/cli/login", cli_approvals::create, |waiting: Query<Waiting>|);
            route.middleware(admins_only).group(|route| {
                page!(route, "/admin", admin_overview::show, | |);
                page!(route, "/admin/accounts", admin_accounts::index, |search: Query<Search>|);
                page!(route, "/admin/accounts/{id}", admin_accounts::show, |id: Params<u64>|);
                page!(route, "/admin/shares", admin_shares::index, |search: Query<ShareSearch>|);
                page!(route, "/admin/reports", admin_reports::index, | |);
            });
        });
    });
}

fn accounts(route: &mut Router) {
    route.middleware(RedirectIfAuthenticated).group(|route| {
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
        route.put("/account", account::update);
        route.delete("/account", account::destroy);
        route.post("/account/tokens", api_tokens::store);
        route.delete("/account/tokens/{id}", api_tokens::destroy);
        route
            .post("/cli/login", cli_approvals::store)
            .middleware(Throttle::per_minute(10).bucket("cli-approval"));
        route.delete("/account/history", account_history::destroy);
        route.delete("/account/shares/{id}", account_shares::destroy);
        route.delete("/account/dropboxes/{id}", account_dropboxes::destroy);

        route.middleware(admins_only).group(|route| {
            route.delete("/admin/accounts/{id}", admin_accounts::destroy);
            route.post("/admin/accounts/{id}/suspension", admin_suspensions::store);
            route.delete("/admin/accounts/{id}/suspension", admin_suspensions::destroy);
            route.post("/admin/reports/{id}/resolution", admin_report_resolutions::store);
            route.delete("/admin/reports/{id}/resolution", admin_report_resolutions::destroy);
            route.post("/admin/shares/{id}/hold", admin_share_holds::store);
            route.delete("/admin/shares/{id}/hold", admin_share_holds::destroy);
            route.delete("/admin/shares/{id}", admin_shares::destroy);
        });
    });
}
