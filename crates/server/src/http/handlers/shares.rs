use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::http::Created;
use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use zeroshare_protocol::{CreatedShare, MAX_MANIFEST_LENGTH, ShareDetails, Token, TokenHash, part_size};

use super::{find_available, find_owned};
use crate::config::Shares;
use crate::models::{Share, ShareStatus, share_id};
use crate::services::ObjectStore;
use crate::shares;

#[laravel::input]
#[validate(anyone)]
pub struct NewShare {
    #[validate(required)]
    manifest: String,
    #[validate(min_value(16))]
    size: u64,
    #[validate(required)]
    access_hash: String,
    #[validate(required)]
    owner_hash: String,
    #[validate(min_value(60))]
    expires_in: u64,
    #[validate(min_value(1))]
    max_downloads: Option<u32>,
}

pub async fn store(
    store: Inject<ObjectStore>,
    input: ValidRequest<NewShare>,
) -> laravel::Result<Created<CreatedShare>> {
    let (input, request) = input.into_parts();
    let config = laravel::config();
    let limits = config.section::<Shares>();
    authorize_upload(limits, &request)?;
    check_limits(&input, limits)?;

    let key = new_object_key()?;
    let upload_id = store.start_upload(&key).await?;
    let created = create!(Share {
        object_key: key.clone(),
        status: ShareStatus::Uploading,
        manifest: input.manifest,
        size: i64::try_from(input.size)?,
        upload_id: upload_id.clone(),
        access_hash: input.access_hash,
        owner_hash: input.owner_hash,
        max_downloads: input.max_downloads.map(i64::from),
        expires_at: laravel::now()
            .plus(i64::try_from(input.expires_in)?.seconds())
            .timestamp(),
    })
    .await;

    let share = match created {
        Ok(share) => share,
        Err(error) => {
            store.abort_upload(&key, &upload_id).await?;
            return Err(error);
        }
    };

    Ok(Created(CreatedShare {
        id: share_id::encode(share.id)?,
        part_size: part_size(input.size),
        expires_at: share.expires_at.to_string(),
    }))
}

pub async fn show(Params(id): Params<String>, request: Request) -> laravel::Result<Json<ShareDetails>> {
    let share = find_available(&id, &request).await?;

    Ok(Json(ShareDetails {
        size: u64::try_from(share.size)?,
        expires_at: share.expires_at.to_string(),
        downloads_left: share.downloads_left().map(u32::try_from).transpose()?,
        manifest: share.manifest,
    }))
}

pub async fn destroy(
    Params(id): Params<String>,
    store: Inject<ObjectStore>,
    request: Request,
) -> laravel::Result<NoContent> {
    let share = find_owned(&id, &request).await?;
    shares::remove(share, &store).await?;

    Ok(NoContent)
}

fn authorize_upload(limits: &Shares, request: &Request) -> laravel::Result<()> {
    let Some(expected) = &limits.upload_token else {
        return Ok(());
    };
    let presented = request.bearer_token().and_then(|token| token.parse::<Token>().ok());
    let expected: Token = expected.parse()?;
    laravel::abort_if(!presented.is_some_and(|token| expected.hash().matches(&token)), 401)
}

fn check_limits(input: &NewShare, limits: &Shares) -> laravel::Result<()> {
    if input.size > limits.max_size {
        laravel::abort!(422, "Shares may be at most {} bytes.", limits.max_size);
    }
    if input.expires_in > limits.max_expiry {
        laravel::abort!(422, "Shares may last at most {} seconds.", limits.max_expiry);
    }
    if input.manifest.len() > MAX_MANIFEST_LENGTH || STANDARD.decode(&input.manifest).is_err() {
        laravel::abort!(422, "The manifest is too large or isn't base64.");
    }
    if [&input.access_hash, &input.owner_hash]
        .iter()
        .any(|hash| hash.parse::<TokenHash>().is_err())
    {
        laravel::abort!(422, "The token hashes are malformed.");
    }

    Ok(())
}

/// Generates a key that no other object has, even if share numbers ever start over.
fn new_object_key() -> laravel::Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes)?;

    Ok(format!("shares/{:032x}", u128::from_be_bytes(bytes)))
}
