//! What happens to shares outside of a single request.

use laravel::prelude::*;

use crate::models::{Share, ShareStatus};
use crate::services::ObjectStore;

/// How long a download URL works. Shares that expired or ran out of downloads keep their files
/// this long, so that downloads that already started can finish, or resume after a dropped connection.
pub const DOWNLOAD_URL_HOURS: i64 = 6;

/// How long a sender has to finish uploading.
const UPLOAD_HOURS: i64 = 24;

const PRUNE_BATCH: u64 = 500;

/// Deletes a share's content, then its record, so that a failure never orphans content.
pub async fn remove(share: Share, store: &ObjectStore) -> laravel::Result<()> {
    store.delete(&share.object_key, &share.upload_id).await?;
    share.delete().await?;

    Ok(())
}

/// Removes shares that expired or ran out of downloads long enough ago, or never finished uploading.
pub async fn prune() -> laravel::Result<()> {
    let store = laravel::resolve::<ObjectStore>().await?;
    let now = laravel::now();
    let upload_deadline = now.minus(UPLOAD_HOURS.hours()).timestamp();
    let download_deadline = now.minus(DOWNLOAD_URL_HOURS.hours()).timestamp();

    let expired = Share::expires_at.le(download_deadline);
    let abandoned = Share::status.eq(ShareStatus::Uploading) & Share::created_at.le(upload_deadline);
    let exhausted = Share::downloads.ge(Share::max_downloads) & Share::updated_at.le(download_deadline);

    let shares = Share::query()
        .filter(expired | abandoned | exhausted)
        .order_by(Share::expires_at)
        .limit(PRUNE_BATCH)
        .get()
        .await?;

    for share in shares {
        let id = share.id;
        if let Err(error) = remove(share, &store).await {
            tracing::error!(id, %error, "could not prune share");
        }
    }

    Ok(())
}
