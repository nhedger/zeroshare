use laravel::inertia::{self, props};
use laravel::prelude::*;

use crate::http::handlers::share_pages;
use crate::http::toast;
use crate::locale;
use crate::notifications::{self, Target};

/// Asks before confirming, because mail scanners open links without anyone clicking them.
pub async fn show(Params((kind, id)): Params<(String, String)>, request: Request) -> laravel::Result<Response> {
    let pending = match valid_target(&kind, &id, &request) {
        Some(target) => notifications::pending(target).await?,
        None => None,
    };
    let Some(email) = pending else {
        return Ok(expired()?.into_response());
    };
    let action = request
        .uri()
        .path_and_query()
        .map_or_else(|| request.path().to_owned(), ToString::to_string);

    Ok(inertia::render("ConfirmEmail", props! { email, kind, action }).into_response())
}

pub async fn store(Params((kind, id)): Params<(String, String)>, request: Request) -> laravel::Result<Redirect> {
    let Some(target) = valid_target(&kind, &id, &request) else {
        return expired();
    };
    if !notifications::confirm(target).await? {
        return expired();
    }

    let text = locale::text();
    toast::success(match target {
        Target::Share(_) => text.email_confirmed_share,
        Target::Dropbox(_) => text.email_confirmed_dropbox,
    })?;

    Ok(redirect!(share_pages::create))
}

/// The share or dropbox that a link names, if its signature is right and hasn't lapsed.
fn valid_target(kind: &str, id: &str, request: &Request) -> Option<Target> {
    request
        .has_valid_signature()
        .then(|| Target::from_path(kind, id))
        .flatten()
}

fn expired() -> laravel::Result<Redirect> {
    toast::error(locale::text().confirmation_expired)?;

    Ok(redirect!(share_pages::create))
}
