use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::api::{
    cli_logins, current_api_token, dropbox_uploads, dropboxes, reports, share_completions, share_downloads,
    share_parts, shares, unsubscriptions,
};
use crate::http::middleware::accounts_enabled;

pub fn routes(route: &mut Router) {
    route
        .post("/shares", shares::store)
        .middleware(Throttle::per_minute(20).bucket("create"));
    route
        .post("/dropboxes", dropboxes::store)
        .middleware(Throttle::per_minute(20).bucket("create"));

    // Mail clients' one-click unsubscribe, from the header of emails about downloads and arrivals.
    route
        .post("/notifications/{kind}/{id}/unsubscribe", unsubscriptions::store)
        .middleware(Throttle::per_minute(10).bucket("email-unsubscription"));

    route
        .post("/reports", reports::store)
        .middleware(Throttle::per_minute(5).bucket("reports"));

    // Clients ask for each 8 MiB part as they reach it, so a low limit would slow large uploads down...
    route
        .post("/shares/{id}/parts", share_parts::store)
        .middleware(Throttle::per_minute(6000).bucket("parts"));

    route
        .middleware(Throttle::per_minute(600).bucket("shares"))
        .group(|route| {
            route.get("/shares/{id}", shares::show);
            route.delete("/shares/{id}", shares::destroy);
            route.post("/shares/{id}/completion", share_completions::store);
            route.post("/shares/{id}/downloads", share_downloads::store);
            route.get("/dropboxes/{id}", dropboxes::show);
            route.delete("/dropboxes/{id}", dropboxes::destroy);
            route.get("/dropboxes/{id}/uploads", dropbox_uploads::index);
            route.delete("/dropboxes/{id}/uploads/{upload}", dropbox_uploads::destroy);
        });

    route.middleware(accounts_enabled).group(|route| {
        route
            .post("/cli-logins", cli_logins::store)
            .middleware(Throttle::per_minute(10).bucket("cli-login"));
        // The client checks every few seconds while it waits.
        route
            .get("/cli-logins/current", cli_logins::show)
            .middleware(Throttle::per_minute(60).bucket("cli-login-status"));
        route
            .delete("/tokens/current", current_api_token::destroy)
            .middleware(Throttle::per_minute(20).bucket("tokens"));
    });
}
