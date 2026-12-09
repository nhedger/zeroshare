//! Signing in the command-line client from a browser, like a device code.
//!
//! `zs login` makes a token and sends only its hash, with a short code. Someone signed in to the
//! web client approves the code, which turns the hash into one of their API tokens. The client
//! has held the token all along, so the token itself never crosses the network until it's used.

use laravel::model::create;
use laravel::prelude::*;
use laravel::time::ToSpan;
use zeroshare_protocol::{Token, TokenHash};

use crate::models::{ApiToken, CliLogin, User};

/// How long a code works.
pub const MINUTES: i64 = 10;

/// How often the client asks whether it's approved.
pub const INTERVAL_SECONDS: u64 = 5;

/// Consonants only, so that codes don't spell words, and none that look alike.
const ALPHABET: &[u8] = b"BCDFGHJKLMNPQRSTVWXZ";
const CODE_LENGTH: usize = 8;

/// Where a client's sign-in stands, as the client asks with its token.
pub enum Status {
    Waiting,
    /// Approved by the account with this address.
    Approved(String),
    /// Expired, declined, or never started.
    Gone,
}

/// Starts a sign-in for the token with this hash, and returns its code.
pub async fn start(token_hash: TokenHash, name: &str) -> laravel::Result<String> {
    let code = code()?;
    create!(CliLogin {
        code: &code,
        token_hash: token_hash.to_string(),
        name,
        expires_at: laravel::now().plus(MINUTES.minutes()).timestamp(),
    })
    .await?;

    Ok(code)
}

/// The sign-in waiting for this code, however it's typed.
pub async fn waiting(code: &str) -> laravel::Result<Option<CliLogin>> {
    let Some(code) = normalize(code) else {
        return Ok(None);
    };

    CliLogin::first_where(CliLogin::code.eq(code) & CliLogin::expires_at.gt(laravel::now().timestamp())).await
}

/// Lets the client waiting for this code sign in as `user`. Returns `false` if no client is waiting.
pub async fn approve(user: &User, code: &str) -> laravel::Result<bool> {
    let Some(login) = waiting(code).await? else {
        return Ok(false);
    };
    create!(ApiToken {
        user_id: user.id,
        name: &login.name,
        token_hash: &login.token_hash,
    })
    .await?;
    login.delete().await?;

    Ok(true)
}

pub async fn status(token: &Token) -> laravel::Result<Status> {
    let hash = token.hash().to_string();
    let waiting = CliLogin::first_where(
        CliLogin::token_hash.eq(hash.as_str()) & CliLogin::expires_at.gt(laravel::now().timestamp()),
    )
    .await?;
    if waiting.is_some() {
        return Ok(Status::Waiting);
    }

    let Some(api_token) = ApiToken::first_where(ApiToken::token_hash.eq(hash)).await? else {
        return Ok(Status::Gone);
    };
    Ok(User::find(api_token.user_id)
        .await?
        .map_or(Status::Gone, |user| Status::Approved(user.email)))
}

/// Removes sign-ins that nobody approved in time.
pub async fn prune() -> laravel::Result<()> {
    CliLogin::query()
        .filter(CliLogin::expires_at.le(laravel::now().timestamp()))
        .delete()
        .await?;

    Ok(())
}

/// A code such as `WDJB-MJHT`, without the bias that taking a remainder would add.
fn code() -> laravel::Result<String> {
    let limit = u8::MAX - u8::MAX % ALPHABET.len() as u8;
    let mut letters = String::with_capacity(CODE_LENGTH + 1);
    while letters.len() < CODE_LENGTH {
        let mut bytes = [0; 16];
        getrandom::fill(&mut bytes)?;
        for byte in bytes.into_iter().filter(|byte| *byte < limit) {
            if letters.len() < CODE_LENGTH {
                letters.push(ALPHABET[usize::from(byte) % ALPHABET.len()].into());
            }
        }
    }
    letters.insert(CODE_LENGTH / 2, '-');

    Ok(letters)
}

/// Accepts a code in lowercase, without its dash, or with spaces.
fn normalize(code: &str) -> Option<String> {
    let mut letters: String = code
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if letters.len() != CODE_LENGTH || !letters.bytes().all(|byte| ALPHABET.contains(&byte)) {
        return None;
    }
    letters.insert(CODE_LENGTH / 2, '-');

    Some(letters)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_two_groups_of_four_consonants() {
        for _ in 0..100 {
            let code = code().unwrap();
            assert_eq!(normalize(&code).as_deref(), Some(code.as_str()), "{code}");
        }
    }

    #[test]
    fn codes_can_be_typed_loosely() {
        assert_eq!(normalize(" wdjb mjht ").as_deref(), Some("WDJB-MJHT"));
        assert_eq!(normalize("WDJBMJHT").as_deref(), Some("WDJB-MJHT"));
        assert_eq!(normalize("WDJB-MJH"), None);
        assert_eq!(normalize("AEIO-UAEI"), None);
    }
}
