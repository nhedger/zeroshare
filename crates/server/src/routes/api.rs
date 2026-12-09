use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{dropbox_uploads, dropboxes, share_completions, share_downloads, share_parts, shares};

pub fn routes(route: &mut Router) {
    route
        .post("/shares", shares::store)
        .middleware(Throttle::per_minute(20).bucket("create"));
    route
        .post("/dropboxes", dropboxes::store)
        .middleware(Throttle::per_minute(20).bucket("create"));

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
}
