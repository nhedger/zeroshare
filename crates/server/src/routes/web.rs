use laravel::auth::{Auth, Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::content::LegalDocuments;
use crate::http::handlers::auth::cli_approvals::{self, Waiting};
use crate::http::handlers::auth::{sessions, sign_in_codes, sign_in_links, social_logins};
use crate::http::handlers::{
    account, admin, dropbox_pages, email_confirmations, history, install_script, locale, privacy, report_pages,
    share_pages, terms, unsubscriptions,
};
use crate::http::middleware::{accounts_enabled, admins_only, email_links_enabled, localized, not_suspended};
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

    // Links in emails, which sign the share or dropbox they confirm or stop emails for.
    route.get("/notifications/{kind}/{id}", email_confirmations::show);
    route
        .post("/notifications/{kind}/{id}", email_confirmations::store)
        .middleware(Throttle::per_minute(10).bucket("email-confirmation"));
    route.get("/notifications/{kind}/{id}/unsubscribe", unsubscriptions::show);
    route
        .post("/notifications/{kind}/{id}/unsubscribe", unsubscriptions::store)
        .middleware(Throttle::per_minute(10).bucket("email-unsubscription"));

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
    page!(route, "/history", history::show, |user: Authenticated<User>|).middleware((Authenticate, not_suspended));
    page!(route, "/privacy", privacy::show, |documents: Inject<LegalDocuments>|);
    page!(route, "/terms", terms::show, |documents: Inject<LegalDocuments>|);
    page!(route, "/abuse", report_pages::create, | |);

    route.middleware(accounts_enabled).group(|route| {
        route.middleware(RedirectIfAuthenticated).group(|route| {
            page!(route, "/login", sessions::create, |request: Request|);
            route.middleware(email_links_enabled).group(|route| {
                page!(route, "/login/code", sign_in_codes::create, |session: Session|);
            });
        });
        route.middleware((Authenticate, not_suspended)).group(|route| {
            page!(route, "/account", account::settings::show, |user: Authenticated<User>|);
            page!(route, "/cli/login", cli_approvals::create, |waiting: Query<Waiting>|);
            route.middleware(admins_only).group(|route| {
                page!(route, "/admin", admin::overview::show, | |);
                page!(route, "/admin/accounts", admin::accounts::index, |search: Query<admin::accounts::Search>|);
                page!(route, "/admin/accounts/{id}", admin::accounts::show, |id: Params<u64>|);
                page!(route, "/admin/shares", admin::shares::index, |search: Query<admin::shares::Search>|);
                page!(route, "/admin/reports", admin::reports::index, | |);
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
        route.put("/account", account::settings::update);
        route.delete("/account", account::settings::destroy);
        route.post("/account/tokens", account::api_tokens::store);
        route.delete("/account/tokens/{id}", account::api_tokens::destroy);
        route
            .post("/cli/login", cli_approvals::store)
            .middleware(Throttle::per_minute(10).bucket("cli-approval"));
        route.delete("/account/history", account::history::destroy);
        route.delete("/account/shares/{id}", account::shares::destroy);
        route.delete("/account/dropboxes/{id}", account::dropboxes::destroy);

        route.middleware(admins_only).group(|route| {
            route.delete("/admin/accounts/{id}", admin::accounts::destroy);
            route.post("/admin/accounts/{id}/suspension", admin::suspensions::store);
            route.delete("/admin/accounts/{id}/suspension", admin::suspensions::destroy);
            route.post("/admin/reports/{id}/resolution", admin::report_resolutions::store);
            route.delete("/admin/reports/{id}/resolution", admin::report_resolutions::destroy);
            route.post("/admin/shares/batch", admin::share_batches::store);
            route.post("/admin/shares/{id}/hold", admin::share_holds::store);
            route.delete("/admin/shares/{id}/hold", admin::share_holds::destroy);
            route.delete("/admin/shares/{id}", admin::shares::destroy);
        });
    });
}
