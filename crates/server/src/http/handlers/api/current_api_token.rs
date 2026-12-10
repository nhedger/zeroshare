use laravel::http::NoContent;
use laravel::prelude::*;
use zeroshare_protocol::Token;

use crate::models::ApiToken;

/// Revokes the token the request comes with, for `zs logout`.
pub async fn destroy(request: Request) -> laravel::Result<NoContent> {
    let Some(token) = request.bearer_token().and_then(|token| token.parse::<Token>().ok()) else {
        return Err(laravel::abort(401));
    };
    let deleted = ApiToken::query()
        .filter(ApiToken::token_hash.eq(token.hash().to_string()))
        .delete()
        .await?;
    laravel::abort_if(deleted == 0, 401)?;

    Ok(NoContent)
}
