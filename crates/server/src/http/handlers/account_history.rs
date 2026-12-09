use laravel::model::update;
use laravel::prelude::*;

use crate::models::{Share, User};

/// Clears what the account sent from its history, and forgets the titles. The files stay until they expire.
pub async fn destroy(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    update!(Share::query()
        .filter(Share::user_id.eq(user.id))
        .filter(Share::cleared_at.is_null()) {
        cleared_at: Some(laravel::now().timestamp()),
        title: None,
    })
    .await?;

    Ok(Redirect::back())
}
