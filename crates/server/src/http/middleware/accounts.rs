use laravel::auth::{Auth, Authenticate};
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::config::Accounts;
use crate::http::toast;
use crate::locale;
use crate::models::User;

/// Hides the account pages on servers where nobody can sign in.
#[middleware]
pub async fn accounts_enabled(request: Request, next: Next) -> laravel::Result<Response> {
    let config = laravel::config();
    laravel::abort_if(!config.section::<Accounts>().enabled(&config), 404)?;

    Ok(next.run(request).await)
}

/// Hides signing in by email on servers that don't offer it.
#[middleware]
pub async fn email_links_enabled(request: Request, next: Next) -> laravel::Result<Response> {
    laravel::abort_if(!laravel::config().section::<Accounts>().email_links, 404)?;

    Ok(next.run(request).await)
}

/// Sends guests to sign in where only signed-in people can send, and lets everyone through elsewhere.
#[middleware]
pub async fn signed_in_if_required(request: Request, next: Next) -> laravel::Result<Response> {
    let config = laravel::config();
    if config.section::<Accounts>().locks_out_guests(&config) {
        return Authenticate.handle(request, next).await;
    }

    Ok(next.run(request).await)
}

/// Signs out an account that an admin suspended since it signed in.
#[middleware]
pub async fn not_suspended(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if auth.user().await?.is_some_and(|user| user.suspended_at.is_some()) {
        auth.logout().await?;
        toast::error(locale::text().account_suspended)?;
        return Ok(Redirect::to("/login").into_response());
    }

    Ok(next.run(request).await)
}

/// Opens the admin pages to admins only, and hides them from everyone else.
#[middleware]
pub async fn admins_only(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    let user = auth.user().await?;
    laravel::abort_unless(user.is_some_and(|user| user.is_admin), 404)?;

    Ok(next.run(request).await)
}
