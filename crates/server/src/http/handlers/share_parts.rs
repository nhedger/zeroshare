use std::time::Duration;

use laravel::prelude::*;
use laravel::validation::ValidRequest;
use zeroshare_protocol::{MAX_PARTS_PER_REQUEST, SignedPart, part_length};

use super::find_owned;
use crate::models::ShareStatus;
use crate::services::ObjectStore;

const PART_URL_LIFETIME: Duration = Duration::from_secs(60 * 60);

#[laravel::input]
#[validate(anyone)]
pub struct PartNumbers {
    #[validate(required)]
    numbers: Vec<u32>,
}

pub async fn store(
    Params(id): Params<String>,
    store: Inject<ObjectStore>,
    input: ValidRequest<PartNumbers>,
) -> laravel::Result<Json<Vec<SignedPart>>> {
    let (input, request) = input.into_parts();
    let share = find_owned(&id, &request).await?;
    laravel::abort_if(share.status != ShareStatus::Uploading || share.is_expired(), 409)?;
    laravel::abort_if(input.numbers.len() > MAX_PARTS_PER_REQUEST, 422)?;

    let mut parts = Vec::with_capacity(input.numbers.len());
    for number in input.numbers {
        let length = part_length(u64::try_from(share.size)?, number).or_abort(422)?;
        let url = store
            .part_url(
                &share.object_key(),
                &share.upload_id,
                i32::try_from(number)?,
                i64::try_from(length)?,
                PART_URL_LIFETIME,
            )
            .await?;
        parts.push(SignedPart { number, url });
    }

    Ok(Json(parts))
}
