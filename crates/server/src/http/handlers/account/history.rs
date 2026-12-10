use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Share, User};

/// Clears what the account sent from its history. The files, and their titles, stay until they expire.
pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(Share::query()
        .filter(Share::user_id.eq(user.id))
        .filter(Share::cleared_at.is_null()) {
        cleared_at: Some(laravel::now().timestamp()),
    })
    .await?;

    Ok(Redirect::back())
}
