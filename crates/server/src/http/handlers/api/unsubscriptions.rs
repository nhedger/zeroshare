use laravel::http::NoContent;
use laravel::prelude::*;

use crate::notifications::{self, Target};

/// Stops emails at once, for the one-click unsubscribe that mail clients offer from the email's
/// `List-Unsubscribe` header (RFC 8058). The signed link is the proof: there's no page to ask on.
pub async fn store(Params((kind, id)): Params<(String, String)>, request: Request) -> laravel::Result<NoContent> {
    let target = request
        .has_valid_signature()
        .then(|| Target::from_path(&kind, &id))
        .flatten();
    let Some(target) = target else {
        laravel::abort!(403, "This link has expired or isn't valid.");
    };
    // Already stopped is as good as stopped, for a client that asks twice.
    notifications::stop(target).await?;

    Ok(NoContent)
}
