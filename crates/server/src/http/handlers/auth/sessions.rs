use laravel::auth::Auth;
use laravel::cookie::Cookie;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::invalid;

use super::{sign_in_codes, sign_in_links};
use crate::accounts;
use crate::config::Accounts;
use crate::http::handlers::share_pages;
use crate::http::toast;
use crate::locale;
use crate::models::User;
use crate::sign_in;

/// Where the code page finds the address that a code was sent to.
pub const PENDING_EMAIL: &str = "sign_in_email";

/// The way this browser last signed in, `email` or a provider's ID, for the login page to point out.
pub const LAST_SIGN_IN: &str = "last_sign_in";

/// Remembers how this browser signed in, once it did.
pub fn remember_method(redirect: Redirect, method: &str) -> Redirect {
    redirect.with_cookie(Cookie::new(LAST_SIGN_IN, method).forever())
}

#[laravel::input]
#[validate(anyone)]
pub struct SignInRequest {
    #[transform(lowercase)]
    #[validate(required, email, max_length(254))]
    email: String,
}

#[laravel::auth::page(login)]
pub async fn create(request: Request) -> Page {
    let config = laravel::config();
    let accounts = config.section::<Accounts>();
    let providers = accounts.providers(&config);
    // Only a way that's still on offer.
    let last_used = request.cookie(LAST_SIGN_IN).filter(|method| {
        (method == "email" && accounts.email_links) || providers.iter().any(|provider| provider.id == method)
    });

    inertia::render(
        "auth/Login",
        props! {
            emailLinks => accounts.email_links,
            providers,
            lastUsed => last_used,
        },
    )
}

/// Emails a link and a code to sign in with, then asks for the code.
pub async fn store(session: Session, Valid(form): Valid<SignInRequest>) -> laravel::Result<Redirect> {
    if !laravel::config().section::<Accounts>().allows(&form.email) {
        invalid!(email => locale::text().address_not_allowed);
    }

    // Each request sends an email, so an address gets only a few, whoever asks.
    if rate_limit::attempt(&format!("sign-in-email:{}", form.email), Limit::per_hour(5))
        .await?
        .is_err()
    {
        invalid!(email => locale::text().too_many_links);
    }

    sign_in::send(&form.email, |token| route!(sign_in_links::show, token = token)).await?;
    session.put(PENDING_EMAIL, &form.email);

    Ok(redirect!(sign_in_codes::create))
}

/// Signs in the account for an address that a link or code just proved.
pub async fn finish(auth: &Auth<User>, session: &Session, email: &str) -> laravel::Result<Redirect> {
    let config = laravel::config();
    if !config.section::<Accounts>().allows(email) {
        toast::error(locale::text().address_no_longer_allowed)?;
        return Ok(redirect!(create));
    }

    let mut user = sign_in::account(email).await?;
    if user.suspended_at.is_some() {
        toast::error(locale::text().account_suspended)?;
        return Ok(redirect!(create));
    }
    accounts::remember_locale(&mut user).await?;
    auth.login(&user).remember(true).await?;
    session.forget(PENDING_EMAIL);

    Ok(remember_method(Redirect::intended(share_pages::create, ()), "email"))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/"))
}
