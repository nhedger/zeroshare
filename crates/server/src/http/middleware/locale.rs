use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::locale::{COOKIE, Locale};

/// Picks the request's language: the one the visitor chose, or else their browser's.
#[middleware]
pub async fn set_locale(request: Request, next: Next) -> Response {
    let locale = request
        .cookie(COOKIE)
        .and_then(|code| Locale::from_code(&code))
        .or_else(|| request.header("accept-language").and_then(Locale::negotiate))
        .unwrap_or_default();
    locale.apply();
    laravel::view::share("locale", locale.code());

    next.run(request).await
}
