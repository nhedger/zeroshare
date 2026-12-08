use std::time::Duration;

use laravel::model::update;
use laravel::prelude::*;
use zeroshare_protocol::Download;

use super::find_available;
use crate::models::Share;
use crate::services::ObjectStore;
use crate::shares::DOWNLOAD_URL_HOURS;

pub async fn store(
    Params(id): Params<String>,
    store: Inject<ObjectStore>,
    request: Request,
) -> laravel::Result<Json<Download>> {
    let share = find_available(&id, &request).await?;

    // The limit is checked again in the UPDATE itself, so concurrent requests can't exceed it...
    let has_downloads_left = Share::max_downloads.is_null() | Share::downloads.lt(Share::max_downloads);
    let claimed = update!(Share::query().filter(Share::id.eq(&share.id)).filter(has_downloads_left) {
        downloads += 1,
    })
    .await?;
    laravel::abort_if(claimed == 0, 404)?;

    let seconds_left = share.expires_at.as_second() - laravel::now().timestamp().as_second();
    let lifetime = seconds_left.clamp(1, DOWNLOAD_URL_HOURS * 60 * 60);
    let url = store
        .download_url(&share.object_key(), Duration::from_secs(lifetime.unsigned_abs()))
        .await?;

    Ok(Json(Download { url }))
}
