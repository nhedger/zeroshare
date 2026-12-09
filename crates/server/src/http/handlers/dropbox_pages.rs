use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::share_pages::{sending, sign_in_first};
use crate::config::Shares;
use crate::models::User;

/// The form that creates a dropbox.
pub async fn create(auth: Auth<User>, session: Session) -> laravel::Result<Response> {
    if let Some(sign_in) = sign_in_first(&auth, &session, "/dropbox").await? {
        return Ok(sign_in.into_response());
    }
    let max_expiry = laravel::config().section::<Shares>().max_expiry;

    Ok(inertia::render(
        "CreateDropbox",
        props! {
            maxExpiry => max_expiry,
            sending => sending(&auth).await?,
        },
    )
    .into_response())
}

/// The page that sends files to a dropbox. Its link's fragment holds the dropbox's address.
pub async fn show(Params(dropbox): Params<String>) -> Page {
    let config = laravel::config();
    let limits = config.section::<Shares>();

    inertia::render(
        "Send",
        props! {
            maxSize => limits.max_size,
            maxExpiry => limits.max_expiry,
            dropbox,
        },
    )
}

/// The owner's page, which lists what the dropbox received. Its link's fragment holds the key.
pub async fn files(Params(id): Params<String>) -> Page {
    inertia::render("DropboxFiles", props! { id })
}
