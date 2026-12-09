pub mod account;
pub mod account_dropboxes;
pub mod account_history;
pub mod account_shares;
pub mod admin_accounts;
pub mod admin_overview;
pub mod admin_report_resolutions;
pub mod admin_reports;
pub mod admin_share_holds;
pub mod admin_shares;
pub mod admin_suspensions;
pub mod api_tokens;
pub mod cli_approvals;
pub mod cli_logins;
pub mod current_api_token;
pub mod dropbox_pages;
pub mod dropbox_uploads;
pub mod dropboxes;
pub mod history;
pub mod install_script;
pub mod locale;
pub mod privacy;
pub mod report_pages;
pub mod reports;
pub mod sessions;
pub mod share_completions;
pub mod share_downloads;
pub mod share_pages;
pub mod share_parts;
pub mod shares;
pub mod sign_in_codes;
pub mod sign_in_links;
pub mod social_logins;
pub mod terms;

use laravel::prelude::*;
use zeroshare_protocol::{Token, TokenHash};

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
