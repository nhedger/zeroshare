pub mod dropbox_pages;
pub mod dropbox_uploads;
pub mod dropboxes;
pub mod share_completions;
pub mod share_downloads;
pub mod share_pages;
pub mod share_parts;
pub mod shares;

use laravel::prelude::*;
use zeroshare_protocol::{Token, TokenHash};

use crate::config::Shares;
use crate::models::{Dropbox, Share, share_id};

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

/// Finds a dropbox for a bearer of its owner token, and answers `404` to everyone else.
async fn find_owned_dropbox(id: &str, request: &Request) -> laravel::Result<Dropbox> {
    find_dropbox_with_token(id, request, |dropbox| &dropbox.owner_hash).await
}

/// Finds an open dropbox for a bearer of its upload token, and answers `404` to everyone else.
async fn find_dropbox_for_sender(id: &str, request: &Request) -> laravel::Result<Dropbox> {
    let dropbox = find_dropbox_with_token(id, request, |dropbox| &dropbox.upload_hash).await?;
    laravel::abort_if(dropbox.is_expired(), 404)?;

    Ok(dropbox)
}

async fn find_dropbox_with_token(id: &str, request: &Request, hash: fn(&Dropbox) -> &str) -> laravel::Result<Dropbox> {
    let token: Token = request
        .bearer_token()
        .and_then(|token| token.parse().ok())
        .or_abort(404)?;
    let dropbox = Dropbox::find(share_id::decode(id).or_abort(404)?)
        .await?
        .or_abort(404)?;
    let hash: TokenHash = hash(&dropbox).parse()?;
    laravel::abort_if(!hash.matches(&token), 404)?;

    Ok(dropbox)
}

/// Checks the server's upload token, when it has one.
fn authorize_upload(limits: &Shares, request: &Request) -> laravel::Result<()> {
    let Some(expected) = &limits.upload_token else {
        return Ok(());
    };
    let presented = request.bearer_token().and_then(|token| token.parse::<Token>().ok());
    let expected: Token = expected.parse()?;
    laravel::abort_if(!presented.is_some_and(|token| expected.hash().matches(&token)), 401)
}
