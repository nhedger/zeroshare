use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use laravel::http::{Created, NoContent};
use laravel::model::create;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use zeroshare_protocol::{CreatedDropbox, DropboxDetails, TokenHash};

use super::{find_dropbox_for_sender, find_owned_dropbox};
use crate::accounts;
use crate::config::Shares;
use crate::dropboxes;
use crate::locale::Locale;
use crate::models::{Dropbox, share_id};
use crate::notifications::{self, Target};
use crate::services::ObjectStore;
use crate::titles;

#[laravel::input]
#[validate(anyone)]
pub struct NewDropbox {
    #[validate(required)]
    public_key: String,
    #[validate(required)]
    upload_hash: String,
    #[validate(required)]
    owner_hash: String,
    #[validate(min_value(60))]
    expires_in: u64,
    #[transform(lowercase)]
    #[validate(email, max_length(254))]
    email: Option<String>,
    /// The language to email the owner in, such as `fr`. The client's other languages fall back to English.
    locale: Option<String>,
    #[validate(max_length(100))]
    title: Option<String>,
}

pub async fn store(input: ValidRequest<NewDropbox>) -> laravel::Result<Created<CreatedDropbox>> {
    let (input, request) = input.into_parts();
    let config = laravel::config();
    let sender = accounts::sender(&request).await?;
    let limits = sender.limits(config.section::<Shares>());

    if input.expires_in > limits.max_expiry {
        laravel::abort!(422, "Dropboxes may last at most {} seconds.", limits.max_expiry);
    }
    let is_key = URL_SAFE_NO_PAD
        .decode(&input.public_key)
        .is_ok_and(|bytes| bytes.len() == 32);
    let are_hashes = [&input.upload_hash, &input.owner_hash]
        .iter()
        .all(|hash| hash.parse::<TokenHash>().is_ok());
    if !is_key || !are_hashes {
        laravel::abort!(422, "The public key or token hashes are malformed.");
    }
    let (email, confirmed) = notifications::requested(input.email, &sender).await?.unzip();
    let confirmed = confirmed.unwrap_or(false);
    let locale = input
        .locale
        .and_then(|code| Locale::from_code(&code))
        .unwrap_or_default();

    let dropbox = create!(Dropbox {
        public_key: input.public_key,
        upload_hash: input.upload_hash,
        owner_hash: input.owner_hash,
        email: email.clone(),
        email_confirmed_at: confirmed.then(|| laravel::now().timestamp()),
        locale: locale.code(),
        user_id: sender.user_id(),
        title: titles::clean(input.title),
        expires_at: laravel::now()
            .plus(i64::try_from(input.expires_in)?.seconds())
            .timestamp(),
    })
    .await?;

    let email_pending = match &email {
        Some(email) if !confirmed => {
            notifications::ask(Target::Dropbox(dropbox.id), email, dropbox.expires_at, locale)?;
            true
        }
        _ => false,
    };

    Ok(Created(CreatedDropbox {
        id: share_id::encode(dropbox.id)?,
        expires_at: dropbox.expires_at.to_string(),
        email_pending,
    }))
}

pub async fn show(Params(id): Params<String>, request: Request) -> laravel::Result<Json<DropboxDetails>> {
    let dropbox = find_dropbox_for_sender(&id, &request).await?;

    Ok(Json(DropboxDetails {
        expires_at: dropbox.expires_at.to_string(),
        notifies: dropbox.notification_email().is_some(),
        public_key: dropbox.public_key,
        title: dropbox.title,
    }))
}

pub async fn destroy(
    Params(id): Params<String>,
    store: Inject<ObjectStore>,
    request: Request,
) -> laravel::Result<NoContent> {
    let dropbox = find_owned_dropbox(&id, &request).await?;
    dropboxes::remove(dropbox, &store).await?;

    Ok(NoContent)
}
