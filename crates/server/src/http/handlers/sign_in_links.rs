use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;

use super::sessions;
use crate::locale;
use crate::models::User;
use crate::sign_in;

/// Asks before signing in, because mail scanners open links without anyone clicking them.
pub async fn show(Params(token): Params<String>) -> laravel::Result<Response> {
    let Some(email) = sign_in::peek(&token).await? else {
        return Ok(redirect!(sessions::create)
            .with("status", locale::text().link_expired)
            .into_response());
    };

    Ok(inertia::render("auth/ConfirmSignIn", props! { token, email }).into_response())
}

pub async fn store(auth: Auth<User>, session: Session, Params(token): Params<String>) -> laravel::Result<Redirect> {
    let Some(email) = sign_in::redeem_link(&token).await? else {
        return Ok(redirect!(sessions::create).with("status", locale::text().link_expired));
    };

    sessions::finish(&auth, &session, &email).await
}
