use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::locale::{COOKIE, Locale};

/// Picks the request's language: the one its address names, else the one the visitor chose, else
/// their browser's.
#[middleware]
pub async fn set_locale(request: Request, next: Next) -> Response {
    let locale = Locale::from_path(request.path())
        .map(|(locale, _)| locale)
        .or_else(|| chosen(&request))
        .or_else(|| request.header("accept-language").and_then(Locale::negotiate))
        .unwrap_or_default();
    locale.apply();
    laravel::view::share("locale", locale.code());

    next.run(request).await
}

/// Gives a page an address in each language. Asked for without one, it sends visitors to theirs;
/// visited in one, it remembers that language as theirs.
#[middleware]
pub async fn localized(request: Request, next: Next) -> Response {
    let path = request.path().to_owned();
    let Some((locale, _)) = Locale::from_path(&path) else {
        let locale = Locale::current();
        if locale != Locale::En {
            let query = request
                .uri()
                .query()
                .map(|query| format!("?{query}"))
                .unwrap_or_default();
            return Redirect::to(format!("{}{query}", locale.localize(&path))).into_response();
        }
        return next.run(request).await;
    };
    let remembered = chosen(&request) == Some(locale);
    let response = next.run(request).await;

    if remembered {
        response
    } else {
        response.with_cookie(locale.cookie())
    }
}

fn chosen(request: &Request) -> Option<Locale> {
    request.cookie(COOKIE).and_then(|code| Locale::from_code(&code))
}

/// The page a path shows, without its language, or none for the pages people share, which keep
/// one address in every language. These are the routes outside `pages` in `routes/web.rs`.
pub fn localized_page(path: &str) -> Option<&str> {
    if let Some((_, page)) = Locale::from_path(path) {
        return Some(page);
    }
    let shared = ["/s/", "/d/", "/login/link/"]
        .iter()
        .any(|prefix| path.starts_with(prefix));

    (!shared).then_some(path)
}
