use laravel::model::update;
use laravel::prelude::*;

use crate::http::toast;
use crate::locale;
use crate::models::{Share, share_id};

/// Holds a share as evidence: nobody can download it, and it isn't deleted when it expires.
pub async fn store(Params(id): Params<String>) -> laravel::Result<Redirect> {
    let mut share = find(&id).await?;
    if share.held_at.is_none() {
        update!(share {
            held_at: Some(laravel::now().timestamp())
        })
        .await?;
    }

    toast::success(locale::text().share_held)?;

    Ok(Redirect::back())
}

/// Releases a held share: it can be downloaded again until it expires, and the hourly clean-up
/// deletes it once it has.
pub async fn destroy(Params(id): Params<String>) -> laravel::Result<Redirect> {
    let mut share = find(&id).await?;
    update!(share {
        held_at: None::<laravel::time::Timestamp>
    })
    .await?;

    toast::success(locale::text().share_released)?;

    Ok(Redirect::back())
}

async fn find(id: &str) -> laravel::Result<Share> {
    Share::find(share_id::decode(id).or_abort(404)?).await?.or_abort(404)
}
