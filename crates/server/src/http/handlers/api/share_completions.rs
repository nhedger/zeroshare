use laravel::http::NoContent;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use zeroshare_protocol::{UploadedPart, part_count};

use super::find_owned;
use crate::models::ShareStatus;
use crate::services::ObjectStore;
use crate::{dropboxes, shares, stats};

#[laravel::input]
#[validate(anyone)]
pub struct Completion {
    #[validate(required)]
    parts: Vec<CompletedPart>,
}

#[laravel::input]
pub struct CompletedPart {
    number: u32,
    #[validate(required, max_length(255))]
    etag: String,
}

pub async fn store(
    Params(id): Params<String>,
    store: Inject<ObjectStore>,
    input: ValidRequest<Completion>,
) -> laravel::Result<NoContent> {
    let (input, request) = input.into_parts();
    let mut share = find_owned(&id, &request).await?;
    if share.status == ShareStatus::Ready {
        return Ok(NoContent);
    }

    let expected = 1..=part_count(u64::try_from(share.size)?);
    if !input.parts.iter().map(|part| u64::from(part.number)).eq(expected) {
        laravel::abort!(422, "Every part must be listed once, in order.");
    }

    // A retry may follow a completion that reached the bucket but not the database...
    let key = share.object_key.clone();
    let size = match store.size(&key).await? {
        Some(size) => Some(size),
        None => {
            let parts = input
                .parts
                .into_iter()
                .map(|part| UploadedPart {
                    number: part.number,
                    etag: part.etag,
                })
                .collect();
            store.complete_upload(&key, &share.upload_id, parts).await?;
            store.size(&key).await?
        }
    };

    if size != Some(share.size) {
        shares::remove(share, &store).await?;
        laravel::abort!(422, "The uploaded content doesn't have the declared size.");
    }

    let dropbox_id = share.dropbox_id;
    let (size, by_account) = (share.size, share.user_id.is_some());
    update!(share {
        status: ShareStatus::Ready
    })
    .await?;
    stats::count_sent(size, by_account, dropbox_id.is_some()).await?;

    if let Some(dropbox_id) = dropbox_id
        && let Err(error) = dropboxes::notify(dropbox_id).await
    {
        tracing::error!(dropbox_id, %error, "could not email the dropbox's owner");
    }

    Ok(NoContent)
}
