use laravel::auth::Auth;
use laravel::inertia::{self, Page, Props, props};
use laravel::prelude::*;

use crate::accounts;
use crate::config::{Accounts, Limits, Shares};
use crate::http::handlers::auth::sessions;
use crate::models::User;

pub async fn create(auth: Auth<User>, session: Session) -> laravel::Result<Response> {
    if let Some(sign_in) = sign_in_first(&auth, &session, "/").await? {
        return Ok(sign_in.into_response());
    }
    let (limits, account_limits) = visitor_limits(&auth).await?;

    Ok(inertia::render(
        "Send",
        props! {
            maxSize => limits.max_size,
            maxExpiry => limits.max_expiry,
            accountLimits => account_limits,
            sending => sending(&auth).await?,
        },
    )
    .into_response())
}

/// The limits for whoever opens the page, and an account's, when signing in would raise them.
///
/// Guests who can send where there's an upload token have it, and so an account's limits.
pub async fn visitor_limits(auth: &Auth<User>) -> laravel::Result<(Limits, Option<Limits>)> {
    let config = laravel::config();
    let (shares, accounts) = (config.section::<Shares>(), config.section::<Accounts>());
    let signed_in = auth
        .user()
        .await?
        .is_some_and(|user| accounts::may_send(&user, accounts));
    if signed_in || shares.upload_token.is_some() {
        return Ok((shares.account_limits(), None));
    }
    let raised = accounts.enabled(&config) && shares.account_limits() != shares.guest_limits();

    Ok((shares.guest_limits(), raised.then(|| shares.account_limits())))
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

/// What the page needs to send: the pass for a signed-in account, whether the server needs
/// its upload token or an account from everyone else, and whether it may ask for emails.
pub async fn sending(auth: &Auth<User>) -> laravel::Result<Props> {
    let config = laravel::config();
    let accounts = config.section::<Accounts>();
    let pass = match auth.user().await? {
        Some(user) if accounts::may_send(&user, accounts) => Some(accounts::pass(&user)?),
        _ => None,
    };
    let needs_upload_token = config.section::<Shares>().upload_token.is_some();
    let may_notify = !accounts.notifications_need_account || pass.is_some() || needs_upload_token;

    Ok(props! {
        pass,
        needsUploadToken => needs_upload_token,
        needsAccount => accounts.required,
        mayNotify => may_notify,
    })
}
