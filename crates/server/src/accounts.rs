//! Who is sending, and what happens to an account's things when it goes.

use laravel::model::update;
use laravel::prelude::*;
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use zeroshare_protocol::Token;

use crate::config::{Accounts, Limits, Shares};
use crate::dropboxes;
use crate::locale::Locale;
use crate::models::{ApiToken, Dropbox, Share, User};
use crate::services::ObjectStore;
use crate::shares;

/// How long the web client's pass to send works after the page loads.
const PASS_HOURS: i64 = 12;

/// Who is creating a share or a dropbox.
pub enum Sender {
    /// Anyone may send on this server.
    Anyone,
    /// Someone with the server's upload token.
    Operator,
    /// A signed-in account, by its ID.
    Account(u64),
}

impl Sender {
    pub fn user_id(&self) -> Option<u64> {
        match self {
            Self::Account(user_id) => Some(*user_id),
            Self::Anyone | Self::Operator => None,
        }
    }

    pub fn limits(&self, shares: &Shares) -> Limits {
        match self {
            Self::Anyone => shares.guest_limits(),
            Self::Operator | Self::Account(_) => shares.account_limits(),
        }
    }
}

/// Finds out who sent the request, from its bearer token, and answers `401` to those who may not send.
///
/// The token is the server's upload token, an account's API token, or the pass that the web
/// client gets for a signed-in account.
pub async fn sender(request: &Request) -> laravel::Result<Sender> {
    let config = laravel::config();
    let (limits, accounts) = (config.section::<Shares>(), config.section::<Accounts>());
    let Some(presented) = request.bearer_token() else {
        laravel::abort_if(accounts.required || limits.upload_token.is_some(), 401)?;
        return Ok(Sender::Anyone);
    };

    let user = match presented.parse::<Token>() {
        Ok(token) => {
            let is_operator = limits
                .upload_token
                .as_deref()
                .and_then(|expected| expected.parse::<Token>().ok())
                .is_some_and(|expected| expected.hash().matches(&token));
            if is_operator {
                return Ok(Sender::Operator);
            }
            account_for_token(&token).await?
        }
        Err(_) => account_for_pass(presented).await?,
    };

    match user {
        Some(user) if may_send(&user, accounts) => Ok(Sender::Account(user.id)),
        _ => Err(laravel::abort(401)),
    }
}

/// Whether an account may send: its address is confirmed and still allowed, and it isn't suspended.
pub fn may_send(user: &User, accounts: &Accounts) -> bool {
    user.email_verified_at.is_some() && user.suspended_at.is_none() && accounts.allows(&user.email)
}

async fn account_for_token(token: &Token) -> laravel::Result<Option<User>> {
    let Some(mut api_token) = ApiToken::first_where(ApiToken::token_hash.eq(token.hash().to_string())).await? else {
        return Ok(None);
    };
    update!(api_token {
        last_used_at: Some(laravel::now().timestamp())
    })
    .await?;

    User::find(api_token.user_id).await
}

/// The web client's pass, which works for a few hours so that it needs no session.
#[derive(Serialize, Deserialize)]
struct Pass {
    purpose: String,
    user_id: u64,
    expires_at: Timestamp,
}

const PASS_PURPOSE: &str = "zeroshare/send";

/// Issues a pass for the web client to send as this account.
pub fn pass(user: &User) -> laravel::Result<String> {
    laravel::crypt::encrypt(Pass {
        purpose: PASS_PURPOSE.to_owned(),
        user_id: user.id,
        expires_at: laravel::now().plus(PASS_HOURS.hours()).timestamp(),
    })
}

async fn account_for_pass(presented: &str) -> laravel::Result<Option<User>> {
    let Ok(pass) = laravel::crypt::decrypt::<Pass>(presented) else {
        return Ok(None);
    };
    if pass.purpose != PASS_PURPOSE || pass.expires_at <= laravel::now().timestamp() {
        return Ok(None);
    }

    User::find(pass.user_id).await
}

/// Remembers the language the account signs in with, for the emails an admin's actions send it.
pub async fn remember_locale(user: &mut User) -> laravel::Result<()> {
    let locale = Locale::current().code();
    if user.locale.as_deref() != Some(locale) {
        update!(user { locale }).await?;
    }

    Ok(())
}

/// Deletes an account with its shares, dropboxes, and tokens.
pub async fn remove(user: User, store: &ObjectStore) -> laravel::Result<()> {
    for share in Share::query().filter(Share::user_id.eq(user.id)).get().await? {
        shares::remove(share, store).await?;
    }
    for dropbox in Dropbox::query().filter(Dropbox::user_id.eq(user.id)).get().await? {
        dropboxes::remove(dropbox, store).await?;
    }
    ApiToken::query().filter(ApiToken::user_id.eq(user.id)).delete().await?;
    user.delete().await?;

    Ok(())
}
