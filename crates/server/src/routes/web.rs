use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.view("/", "home");
    route.view("/s/{id}", "share");

    route.fallback(async || laravel::abort(404));
}
