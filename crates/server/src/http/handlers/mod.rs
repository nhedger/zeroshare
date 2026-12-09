pub mod share_completions;
pub mod share_downloads;
pub mod share_pages;
pub mod share_parts;
pub mod shares;

use laravel::prelude::*;
use zeroshare_protocol::{Token, TokenHash};

use crate::models::{Share, share_id};

/// Finds the share for a bearer of its owner token, and answers `404` to everyone else.
async fn find_owned(id: &str, request: &Request) -> laravel::Result<Share> {
    find_with_token(id, request, |share| &share.owner_hash).await
}

/// Finds a downloadable share for a bearer of its access token, and answers `404` to everyone else.
async fn find_available(id: &str, request: &Request) -> laravel::Result<Share> {
    let share = find_with_token(id, request, |share| &share.access_hash).await?;
    laravel::abort_if(!share.is_available(), 404)?;

    Ok(share)
}

async fn find_with_token(id: &str, request: &Request, hash: fn(&Share) -> &str) -> laravel::Result<Share> {
    let token: Token = request
        .bearer_token()
        .and_then(|token| token.parse().ok())
        .or_abort(404)?;
    let share = Share::find(share_id::decode(id).or_abort(404)?).await?.or_abort(404)?;
    let hash: TokenHash = hash(&share).parse()?;
    laravel::abort_if(!hash.matches(&token), 404)?;

    Ok(share)
}
