use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use laravel::http::Created;
use laravel::http::NoContent;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::ValidRequest;
use zeroshare_protocol::{CreatedShare, MAX_MANIFEST_LENGTH, SEALED_SECRET_SIZE, ShareDetails, TokenHash, part_size};

use super::{find_available, find_dropbox_for_sender, find_owned};
use crate::accounts;
use crate::config::{Limits, Shares};
use crate::locale::Locale;
use crate::models::{Dropbox, Share, ShareStatus, share_id};
use crate::notifications::{self, Target};
use crate::services::ObjectStore;
use crate::shares;
use crate::titles;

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
    dropbox: Option<String>,
    sealed_secret: Option<String>,
    #[validate(max_length(100))]
    title: Option<String>,
    #[transform(lowercase)]
    #[validate(email, max_length(254))]
    email: Option<String>,
    /// The language to email the sender in, such as `fr`. The client's other languages fall back to English.
    locale: Option<String>,
}

/// Where a new share goes, and the rules it follows there, which it has been checked against.
struct Destination {
    dropbox_id: Option<u64>,
    user_id: Option<u64>,
    sealed_secret: Option<String>,
    max_downloads: Option<i64>,
    expires_at: Timestamp,
    /// The address to tell of downloads, and whether it's already confirmed.
    email: Option<(String, bool)>,
}

pub async fn store(
    store: Inject<ObjectStore>,
    input: ValidRequest<NewShare>,
) -> laravel::Result<Created<CreatedShare>> {
    let (input, request) = input.into_parts();
    check_input(&input)?;
    let destination = destination(&input, &request).await?;
    let locale = input.locale.as_deref().and_then(Locale::from_code).unwrap_or_default();
    let (email, confirmed) = destination.email.clone().unzip();
    let confirmed = confirmed.unwrap_or(false);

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
        dropbox_id: destination.dropbox_id,
        user_id: destination.user_id,
        sealed_secret: destination.sealed_secret,
        max_downloads: destination.max_downloads,
        title: titles::clean(input.title),
        sender_ip: Some(request.ip().to_string()),
        email: email.clone(),
        email_confirmed_at: confirmed.then(|| laravel::now().timestamp()),
        locale: locale.code(),
        expires_at: destination.expires_at,
    })
    .await;

    let share = match created {
        Ok(share) => share,
        Err(error) => {
            store.abort_upload(&key, &upload_id).await?;
            return Err(error);
        }
    };

    let email_pending = match &email {
        Some(email) if !confirmed => {
            notifications::ask(Target::Share(share.id), email, share.expires_at, locale)?;
            true
        }
        _ => false,
    };

    Ok(Created(CreatedShare {
        id: share_id::encode(share.id)?,
        part_size: part_size(input.size),
        expires_at: share.expires_at.to_string(),
        email_pending,
    }))
}

pub async fn show(Params(id): Params<String>, request: Request) -> laravel::Result<Json<ShareDetails>> {
    let share = find_available(&id, &request).await?;

    Ok(Json(ShareDetails {
        size: u64::try_from(share.size)?,
        expires_at: share.expires_at.to_string(),
        downloads_left: share.downloads_left().map(u32::try_from).transpose()?,
        manifest: share.manifest,
        title: share.title,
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

fn check_input(input: &NewShare) -> laravel::Result<()> {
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

/// Uploads to a dropbox take its upload token and last as long as it does. Others need a sender who may send.
async fn destination(input: &NewShare, request: &Request) -> laravel::Result<Destination> {
    let Some(dropbox) = &input.dropbox else {
        laravel::abort_if(input.sealed_secret.is_some(), 422)?;
        let sender = accounts::sender(request).await?;
        let email = notifications::requested(input.email.clone(), &sender).await?;
        let limits = sender.limits(laravel::config().section::<Shares>());
        check_size(input.size, limits)?;
        if input.expires_in > limits.max_expiry {
            laravel::abort!(422, "Shares may last at most {} seconds.", limits.max_expiry);
        }

        return Ok(Destination {
            dropbox_id: None,
            user_id: sender.user_id(),
            sealed_secret: None,
            max_downloads: input.max_downloads.map(i64::from),
            expires_at: laravel::now()
                .plus(i64::try_from(input.expires_in)?.seconds())
                .timestamp(),
            email,
        });
    };

    let dropbox = find_dropbox_for_sender(dropbox, request).await?;
    // What arrives in a dropbox is its owner's, who hears of it in their own way.
    if input.email.is_some() {
        laravel::abort!(422, "Uploads to a dropbox can't ask for emails.");
    }
    check_size(input.size, dropbox_limits(&dropbox))?;
    let sealed_secret = input.sealed_secret.clone().filter(|sealed| {
        STANDARD
            .decode(sealed)
            .is_ok_and(|bytes| bytes.len() == SEALED_SECRET_SIZE)
    });
    let Some(sealed_secret) = sealed_secret else {
        laravel::abort!(422, "Uploads to a dropbox need the share's sealed secret.");
    };

    Ok(Destination {
        dropbox_id: Some(dropbox.id),
        user_id: None,
        sealed_secret: Some(sealed_secret),
        max_downloads: None,
        expires_at: dropbox.expires_at,
        email: None,
    })
}

/// The limits for uploads to a dropbox, which follow its owner's: an account's, or a guest's.
pub fn dropbox_limits(dropbox: &Dropbox) -> Limits {
    let config = laravel::config();
    let shares = config.section::<Shares>();
    if dropbox.user_id.is_some() {
        shares.account_limits()
    } else {
        shares.guest_limits()
    }
}

fn check_size(size: u64, limits: Limits) -> laravel::Result<()> {
    if size > limits.max_size {
        laravel::abort!(422, "Shares may be at most {} bytes.", limits.max_size);
    }

    Ok(())
}

/// Generates a key that no other object has, even if share numbers ever start over.
fn new_object_key() -> laravel::Result<String> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes)?;

    Ok(format!("shares/{:032x}", u128::from_be_bytes(bytes)))
}
