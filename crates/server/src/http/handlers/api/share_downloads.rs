use std::time::Duration;

use laravel::model::update;
use laravel::prelude::*;
use zeroshare_protocol::Download;

use super::find_available;
use crate::models::Share;
use crate::services::ObjectStore;
use crate::shares::DOWNLOAD_URL_HOURS;
use crate::{notifications, stats};

pub async fn store(
    Params(id): Params<String>,
    store: Inject<ObjectStore>,
    request: Request,
) -> laravel::Result<Json<Download>> {
    let share = find_available(&id, &request).await?;

    // The limit is checked again in the UPDATE itself, so concurrent requests can't exceed it...
    let has_downloads_left = Share::max_downloads.is_null() | Share::downloads.lt(Share::max_downloads);
    let claimed = update!(Share::query().filter(Share::id.eq(share.id)).filter(has_downloads_left) {
        downloads += 1,
    })
    .await?;
    laravel::abort_if(claimed == 0, 404)?;
    stats::count_download(share.size).await?;
    if let Err(error) = notifications::share_downloaded(share.id).await {
        tracing::error!(share_id = share.id, %error, "could not email the share's sender");
    }

    // A download that starts just before the share expires may still finish, and resume, with this
    // URL: the files are kept as long as it works.
    let lifetime = Duration::from_secs(DOWNLOAD_URL_HOURS.unsigned_abs() * 60 * 60);
    let url = store.download_url(&share.object_key, lifetime).await?;

    Ok(Json(Download { url }))
}
