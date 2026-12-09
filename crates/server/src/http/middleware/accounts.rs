use laravel::auth::Authenticate;
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::config::Accounts;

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
