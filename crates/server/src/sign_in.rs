//! Signing in with a link or code sent by email, which also proves the address.

use laravel::model::{create, update};
use laravel::prelude::*;
use sha2::{Digest, Sha256};
use zeroshare_protocol::Token;

use crate::mail::SignInLink as SignInEmail;
use crate::models::{SignInLink, User};

/// How long a link and its code work.
pub const MINUTES: i64 = 15;

/// Wrong codes allowed before the code stops working. With a million codes, guessing stays hopeless.
const MAX_ATTEMPTS: i16 = 5;

/// Emails a new link and code, which replace any earlier ones for the address.
///
/// `link` turns the token into the URL that the email links to.
pub async fn send(email: &str, link: impl FnOnce(&str) -> laravel::Result<String>) -> laravel::Result<()> {
    SignInLink::query().filter(SignInLink::email.eq(email)).delete().await?;

    let token = Token::generate()?;
    let code = code()?;
    create!(SignInLink {
        email,
        token_hash: token.hash().to_string(),
        code_hash: hash_code(&token, &code),
        attempts: 0,
        expires_at: laravel::now().plus(MINUTES.minutes()).timestamp(),
    })
    .await?;

    // Sent without the queue, so that servers need no worker.
    laravel::mail::to(email).send_background(SignInEmail::new(link(&token.expose())?, code, MINUTES))?;

    Ok(())
}

/// The address that a link was sent to, while it still works.
pub async fn peek(token: &str) -> laravel::Result<Option<String>> {
    Ok(find_by_token(token).await?.map(|link| link.email))
}

/// Uses up a link, and gives the address it proves.
pub async fn redeem_link(token: &str) -> laravel::Result<Option<String>> {
    let Some(link) = find_by_token(token).await? else {
        return Ok(None);
    };
    let email = link.email.clone();
    link.delete().await?;

    Ok(Some(email))
}

/// Uses up the address's code if it's right, or counts a wrong guess against it.
pub async fn redeem_code(email: &str, code: &str) -> laravel::Result<bool> {
    let Some(mut link) =
        SignInLink::first_where(SignInLink::email.eq(email) & SignInLink::expires_at.gt(laravel::now().timestamp()))
            .await?
    else {
        return Ok(false);
    };
    if link.attempts >= MAX_ATTEMPTS {
        return Ok(false);
    }

    let digits: String = code.chars().filter(char::is_ascii_digit).collect();
    if !constant_time_eq(&hash_code_with(&link.token_hash, &digits), &link.code_hash) {
        let attempts = link.attempts + 1;
        update!(link { attempts }).await?;
        return Ok(false);
    }
    link.delete().await?;

    Ok(true)
}

/// The account for a proven address, created the first time it signs in.
pub async fn account(email: &str) -> laravel::Result<User> {
    if let Some(mut user) = User::first_where(User::email.eq(email)).await? {
        if user.email_verified_at.is_none() {
            update!(user {
                email_verified_at: laravel::now()
            })
            .await?;
        }
        return Ok(user);
    }

    create!(User {
        email,
        email_verified_at: laravel::now(),
    })
    .await
}

/// Removes links that expired without being used.
pub async fn prune() -> laravel::Result<()> {
    SignInLink::query()
        .filter(SignInLink::expires_at.le(laravel::now().timestamp()))
        .delete()
        .await?;

    Ok(())
}

async fn find_by_token(token: &str) -> laravel::Result<Option<SignInLink>> {
    let Ok(token) = token.parse::<Token>() else {
        return Ok(None);
    };

    SignInLink::first_where(
        SignInLink::token_hash.eq(token.hash().to_string()) & SignInLink::expires_at.gt(laravel::now().timestamp()),
    )
    .await
}

/// Six random digits, without the bias that taking a remainder would add.
fn code() -> laravel::Result<String> {
    loop {
        let mut bytes = [0; 4];
        getrandom::fill(&mut bytes)?;
        let number = u32::from_le_bytes(bytes);
        if number < u32::MAX - u32::MAX % 1_000_000 {
            return Ok(format!("{:06}", number % 1_000_000));
        }
    }
}

fn hash_code(token: &Token, code: &str) -> String {
    hash_code_with(&token.hash().to_string(), code)
}

/// Codes are hashed with their link's token hash, so that equal codes for different links differ.
fn hash_code_with(token_hash: &str, code: &str) -> String {
    format!("{:x}", Sha256::digest(format!("{token_hash}:{code}")))
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |diff, (x, y)| diff | (x ^ y)) == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_six_digits() {
        for _ in 0..100 {
            let code = code().unwrap();
            assert_eq!(code.len(), 6, "{code}");
            assert!(code.chars().all(|c| c.is_ascii_digit()), "{code}");
        }
    }
}
