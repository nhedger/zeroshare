use laravel::prelude::*;

use crate::http::handlers::{dropbox_pages, share_pages};

pub fn routes(route: &mut Router) {
    route.get("/", share_pages::create);
    route.get("/s/{id}", share_pages::show);
    route.get("/dropbox", dropbox_pages::create);
    route.get("/d/{id}", dropbox_pages::show);
    route.get("/d/{id}/files", dropbox_pages::files);

    route.fallback(async || laravel::abort(404));
}
