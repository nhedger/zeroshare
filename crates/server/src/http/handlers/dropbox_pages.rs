use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::config::Shares;

/// The form that creates a dropbox.
pub async fn create() -> Page {
    let config = laravel::config();
    let limits = config.section::<Shares>();

    inertia::render(
        "CreateDropbox",
        props! {
            maxExpiry => limits.max_expiry,
            needsUploadToken => limits.upload_token.is_some(),
        },
    )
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
            needsUploadToken => false,
            dropbox,
        },
    )
}

/// The owner's page, which lists what the dropbox received. Its link's fragment holds the key.
pub async fn files(Params(id): Params<String>) -> Page {
    inertia::render("DropboxFiles", props! { id })
}
