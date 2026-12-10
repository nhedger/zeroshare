use laravel::prelude::*;

use crate::http::handlers::history;
use crate::http::toast;
use crate::locale;
use crate::models::{Share, User, share_id};
use crate::services::ObjectStore;
use crate::shares;

/// Deletes one of the account's shares. Others' shares answer `404`, as if they didn't exist.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<String>,
    store: Inject<ObjectStore>,
) -> laravel::Result<Redirect> {
    let share = Share::find(share_id::decode(&id).or_abort(404)?)
        .await?
        .filter(|share| share.user_id == Some(user.id))
        .or_abort(404)?;
    shares::remove(share, &store).await?;

    toast::success(locale::text().share_deleted)?;

    // Not back: pages send no referrer, so back would be the last page this session loaded, which
    // may be a share page in another tab, without its key.
    Ok(redirect!(history::show))
}
