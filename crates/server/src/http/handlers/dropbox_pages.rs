use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::share_pages::{sending, sign_in_first, visitor_limits};
use crate::config::Shares;
use crate::http::handlers::api::shares::dropbox_limits;
use crate::models::{Dropbox, User, share_id};

/// The form that creates a dropbox.
pub async fn create(auth: Auth<User>, session: Session) -> laravel::Result<Response> {
    if let Some(sign_in) = sign_in_first(&auth, &session, "/dropbox").await? {
        return Ok(sign_in.into_response());
    }
    let (limits, account_limits) = visitor_limits(&auth).await?;

    Ok(inertia::render(
        "CreateDropbox",
        props! {
            maxExpiry => limits.max_expiry,
            accountLimits => account_limits,
            sending => sending(&auth).await?,
        },
    )
    .into_response())
}

/// The page that sends files to a dropbox, with its owner's limits. Its link's fragment holds
/// the dropbox's address.
pub async fn show(Params(dropbox): Params<String>) -> laravel::Result<Page> {
    let found = match share_id::decode(&dropbox) {
        Some(id) => Dropbox::find(id).await?,
        None => None,
    };
    let limits = match &found {
        Some(found) => dropbox_limits(found),
        None => laravel::config().section::<Shares>().guest_limits(),
    };

    Ok(inertia::render(
        "Send",
        props! {
            maxSize => limits.max_size,
            maxExpiry => limits.max_expiry,
            dropbox,
        },
    ))
}

/// The owner's page, which lists what the dropbox received. Its link's fragment holds the key.
pub async fn files(Params(id): Params<String>) -> Page {
    inertia::render("DropboxFiles", props! { id })
}
