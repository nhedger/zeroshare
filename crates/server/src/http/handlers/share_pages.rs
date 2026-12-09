use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::config::Shares;

pub async fn create() -> Page {
    let config = laravel::config();
    let limits = config.section::<Shares>();

    inertia::render(
        "Send",
        props! {
            maxSize => limits.max_size,
            maxExpiry => limits.max_expiry,
            needsUploadToken => limits.upload_token.is_some(),
        },
    )
}

pub async fn show(Params(id): Params<String>) -> Page {
    inertia::render("Receive", props! { id })
}
