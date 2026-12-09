use laravel::model::update;
use laravel::prelude::*;

use crate::locale;
use crate::models::User;

/// Suspends an account: it's signed out, and can't sign in or send until an admin lifts it.
/// What it already sent stays available until it expires.
pub async fn store(Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let mut user = User::find(id).await?.or_abort(404)?;
    laravel::abort_if(user.is_admin, 403)?;
    if user.suspended_at.is_none() {
        update!(user {
            suspended_at: laravel::now()
        })
        .await?;
    }

    Ok(Redirect::back().with("status", locale::text().admin_account_suspended))
}

pub async fn destroy(Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let mut user = User::find(id).await?.or_abort(404)?;
    update!(user {
        suspended_at: None::<laravel::time::Timestamp>
    })
    .await?;

    Ok(Redirect::back().with("status", locale::text().admin_account_restored))
}
