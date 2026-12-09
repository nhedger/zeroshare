use laravel::auth::Auth;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;

use super::sessions;
use crate::accounts;
use crate::config::{Accounts, Shares};
use crate::models::User;

pub async fn create(auth: Auth<User>, session: Session) -> laravel::Result<Response> {
    if let Some(sign_in) = sign_in_first(&auth, &session, "/").await? {
        return Ok(sign_in.into_response());
    }
    let limits = laravel::config().section::<Shares>().clone();

    Ok(inertia::render(
        "Send",
        props! {
            maxSize => limits.max_size,
            maxExpiry => limits.max_expiry,
            sending => sending(&auth).await?,
        },
    )
    .into_response())
}

/// Where only accounts may send, sends guests to sign in, then back to `path`.
pub async fn sign_in_first(auth: &Auth<User>, session: &Session, path: &str) -> laravel::Result<Option<Redirect>> {
    let config = laravel::config();
    let accounts = config.section::<Accounts>();
    let only_accounts = accounts.required && config.section::<Shares>().upload_token.is_none();
    if !only_accounts || !accounts.enabled(&config) || auth.user().await?.is_some() {
        return Ok(None);
    }
    // The key that `Redirect::intended` reads after signing in, as `Authenticate` sets it.
    session.put("url.intended", path);

    Ok(Some(redirect!(sessions::create)))
}

pub async fn show(Params(id): Params<String>) -> Page {
    inertia::render("Receive", props! { id })
}

/// What the page needs to send: the pass for a signed-in account, or whether the server needs
/// its upload token or an account from everyone else.
pub async fn sending(auth: &Auth<User>) -> laravel::Result<Props> {
    let config = laravel::config();
    let accounts = config.section::<Accounts>();
    let pass = match auth.user().await? {
        Some(user) if accounts::may_send(&user, accounts) => Some(accounts::pass(&user)?),
        _ => None,
    };

    Ok(props! {
        pass,
        needsUploadToken => config.section::<Shares>().upload_token.is_some(),
        needsAccount => accounts.required,
    })
}
