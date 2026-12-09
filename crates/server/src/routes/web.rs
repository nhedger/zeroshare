use laravel::prelude::*;

use crate::http::handlers::share_pages;

pub fn routes(route: &mut Router) {
    route.get("/", share_pages::create);
    route.get("/s/{id}", share_pages::show);

    route.fallback(async || laravel::abort(404));
}
