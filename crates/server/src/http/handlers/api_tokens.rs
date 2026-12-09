use laravel::inertia;
use laravel::model::create;
use laravel::prelude::*;
use zeroshare_protocol::Token;

use crate::http::toast;
use crate::locale;
use crate::models::{ApiToken, User};

#[laravel::input]
#[validate(authenticated)]
pub struct NewApiToken {
    #[validate(required, max_length(100))]
    name: String,
}

/// Creates a token for the command-line client, and shows it once.
pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<NewApiToken>,
) -> laravel::Result<Redirect> {
    let token = Token::generate()?;
    create!(ApiToken {
        user_id: user.id,
        name: &form.name,
        token_hash: token.hash().to_string(),
    })
    .await?;
    inertia::flash("token", token.expose())?;

    Ok(Redirect::back())
}

pub async fn destroy(Authenticated(user): Authenticated<User>, Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let deleted = ApiToken::query()
        .filter(ApiToken::id.eq(id) & ApiToken::user_id.eq(user.id))
        .delete()
        .await?;
    laravel::abort_if(deleted == 0, 404)?;

    toast::success(locale::text().token_revoked)?;

    Ok(Redirect::back())
}
