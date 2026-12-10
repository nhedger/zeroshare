//! What happens to dropboxes outside of a single request.

use laravel::model::update;
use laravel::prelude::*;
use laravel::time::ToSpan;

use crate::mail::FilesArrived;
use crate::models::{Dropbox, Share};
use crate::services::ObjectStore;
use crate::shares::{self, DOWNLOAD_URL_HOURS};

/// At most one email an hour, so that uploads can't flood the owner's inbox.
const NOTIFY_HOURS: i64 = 1;

const PRUNE_BATCH: u64 = 100;

/// Deletes a dropbox's uploads, then the dropbox itself.
pub async fn remove(dropbox: Dropbox, store: &ObjectStore) -> laravel::Result<()> {
    let uploads = Share::query().filter(Share::dropbox_id.eq(dropbox.id)).get().await?;
    for share in uploads {
        shares::remove(share, store).await?;
    }
    dropbox.delete().await?;

    Ok(())
}

/// Removes dropboxes that expired long enough ago that downloads from them have finished, with
/// anything still in them.
pub async fn prune() -> laravel::Result<()> {
    let store = laravel::resolve::<ObjectStore>().await?;
    let dropboxes = Dropbox::query()
        .filter(Dropbox::expires_at.le(laravel::now().minus(DOWNLOAD_URL_HOURS.hours()).timestamp()))
        .order_by(Dropbox::expires_at)
        .limit(PRUNE_BATCH)
        .get()
        .await?;

    for dropbox in dropboxes {
        let id = dropbox.id;
        if let Err(error) = remove(dropbox, &store).await {
            tracing::error!(id, %error, "could not prune dropbox");
        }
    }

    Ok(())
}

/// Emails the owner that files arrived, unless they have no confirmed address or were told recently.
pub async fn notify(dropbox_id: u64) -> laravel::Result<()> {
    let Some(dropbox) = Dropbox::find(dropbox_id).await? else {
        return Ok(());
    };
    let Some(email) = dropbox.notification_email().map(str::to_owned) else {
        return Ok(());
    };

    // Claiming the notification in the UPDATE itself keeps concurrent uploads from sending two...
    let quiet_since = laravel::now().minus(NOTIFY_HOURS.hours()).timestamp();
    let claimed = update!(Dropbox::query()
        .filter(Dropbox::id.eq(dropbox.id))
        .filter(Dropbox::notified_at.is_null() | Dropbox::notified_at.le(quiet_since)) {
        notified_at: Some(laravel::now().timestamp()),
    })
    .await?;
    if claimed == 1 {
        laravel::mail::to(email.as_str()).send_background(FilesArrived::new(&dropbox)?)?;
    }

    Ok(())
}
