use laravel::auth::Auth;
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::validation::invalid;

use super::sessions::{self, PENDING_EMAIL};
use crate::locale;
use crate::models::User;
use crate::sign_in;

#[laravel::input]
#[validate(anyone)]
pub struct EnteredCode {
    #[validate(required, max_length(12))]
    code: String,
}

/// Asks for the code that was just emailed, for when the link opens on another device.
pub async fn create(session: Session) -> Response {
    let Some(email) = session.get::<String>(PENDING_EMAIL) else {
        return redirect!(sessions::create).into_response();
    };

    inertia::render("auth/CheckEmail", props! { email, minutes => sign_in::MINUTES }).into_response()
}

pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<EnteredCode>) -> laravel::Result<Redirect> {
    let Some(email) = session.get::<String>(PENDING_EMAIL) else {
        return Ok(redirect!(sessions::create));
    };
    if !sign_in::redeem_code(&email, &form.code).await? {
        invalid!(code => locale::text().wrong_code);
    }

    sessions::finish(&auth, &session, &email).await
}
