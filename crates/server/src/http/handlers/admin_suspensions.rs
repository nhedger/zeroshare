use laravel::model::update;
use laravel::prelude::*;

use crate::http::toast;
use crate::locale;
use crate::mail::AccountSuspended;
use crate::models::User;

#[laravel::input]
#[validate(authenticated)]
pub struct Suspension {
    /// Whether to email the owner. Not when it would warn someone the police should reach first.
    notify: Option<bool>,
}

/// Suspends an account and, unless asked not to, emails its owner: it's signed out, and can't sign in or send until
/// an admin lifts it. What it already sent stays available until it expires.
pub async fn store(Params(id): Params<u64>, Valid(input): Valid<Suspension>) -> laravel::Result<Redirect> {
    let mut user = User::find(id).await?.or_abort(404)?;
    laravel::abort_if(user.is_admin, 403)?;
    if user.suspended_at.is_none() {
        update!(user {
            suspended_at: laravel::now()
        })
        .await?;
        if input.notify.unwrap_or(true) {
            laravel::mail::to(&user).send_background(AccountSuspended::new(&user))?;
        }
    }

    toast::success(locale::text().admin_account_suspended)?;

    Ok(Redirect::back())
}

pub async fn destroy(Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let mut user = User::find(id).await?.or_abort(404)?;
    update!(user {
        suspended_at: None::<laravel::time::Timestamp>
    })
    .await?;

    toast::success(locale::text().admin_account_restored)?;

    Ok(Redirect::back())
}
