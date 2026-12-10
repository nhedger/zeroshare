use laravel::http::Created;
use laravel::prelude::*;
use zeroshare_protocol::{CliAccount, CliLogin, Token, TokenHash};

use crate::cli_logins::{self, Status};
use crate::http::handlers::auth::cli_approvals;

#[laravel::input]
#[validate(anyone)]
pub struct NewCliLogin {
    #[validate(required)]
    token_hash: String,
    #[validate(required, max_length(100))]
    name: String,
}

/// Starts signing in the command-line client, which someone approves in a browser.
pub async fn store(Valid(input): Valid<NewCliLogin>) -> laravel::Result<Created<CliLogin>> {
    let Ok(token_hash) = input.token_hash.parse::<TokenHash>() else {
        laravel::abort!(422, "The token hash is malformed.");
    };
    let code = cli_logins::start(token_hash, input.name.trim()).await?;
    let url = format!("{}?code={code}", route!(cli_approvals::create)?);

    Ok(Created(CliLogin {
        code,
        url,
        expires_in: cli_logins::MINUTES.unsigned_abs() * 60,
        interval: cli_logins::INTERVAL_SECONDS,
    }))
}

/// Tells the client, by the token it's signing in with, whether it's approved: `202` while it
/// waits, the account once approved, and `404` when it expired or was declined.
pub async fn show(request: Request) -> laravel::Result<Response> {
    let Some(token) = request.bearer_token().and_then(|token| token.parse::<Token>().ok()) else {
        return Err(laravel::abort(401));
    };

    match cli_logins::status(&token).await? {
        Status::Waiting => Ok(StatusCode::ACCEPTED.into_response()),
        Status::Approved(email) => Ok(Json(CliAccount { email }).into_response()),
        Status::Gone => Err(laravel::abort(404)),
    }
}
