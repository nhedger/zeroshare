use laravel::http::NoContent;
use laravel::prelude::*;
use zeroshare_protocol::{DropboxContents, DropboxUpload};

use super::find_owned_dropbox;
use crate::models::{Share, ShareStatus, share_id};
use crate::services::ObjectStore;
use crate::shares;

pub async fn index(Params(id): Params<String>, request: Request) -> laravel::Result<Json<DropboxContents>> {
    let dropbox = find_owned_dropbox(&id, &request).await?;
    laravel::abort_if(dropbox.is_expired(), 404)?;
    let shares = Share::query()
        .filter(Share::dropbox_id.eq(dropbox.id))
        .filter(Share::status.eq(ShareStatus::Ready))
        .order_by(Share::id)
        .get()
        .await?;

    let mut uploads = Vec::with_capacity(shares.len());
    for share in shares {
        uploads.push(DropboxUpload {
            id: share_id::encode(share.id)?,
            sealed_secret: share.sealed_secret.unwrap_or_default(),
            size: u64::try_from(share.size)?,
            created_at: share.created_at.to_string(),
        });
    }

    Ok(Json(DropboxContents {
        expires_at: dropbox.expires_at.to_string(),
        notifies: dropbox.notification_email().is_some(),
        title: dropbox.title,
        uploads,
    }))
}

pub async fn destroy(
    Params((id, upload)): Params<(String, String)>,
    store: Inject<ObjectStore>,
    request: Request,
) -> laravel::Result<NoContent> {
    let dropbox = find_owned_dropbox(&id, &request).await?;
    let share = Share::query()
        .filter(Share::id.eq(share_id::decode(&upload).or_abort(404)?))
        .filter(Share::dropbox_id.eq(dropbox.id))
        .first()
        .await?
        .or_abort(404)?;
    shares::remove(share, &store).await?;

    Ok(NoContent)
}
