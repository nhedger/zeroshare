use laravel::prelude::*;

use crate::dropboxes;
use crate::http::toast;
use crate::locale;
use crate::models::{Dropbox, User, share_id};
use crate::services::ObjectStore;

/// Deletes one of the account's dropboxes with everything in it. Others' answer `404`.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    Params(id): Params<String>,
    store: Inject<ObjectStore>,
) -> laravel::Result<Redirect> {
    let dropbox = Dropbox::find(share_id::decode(&id).or_abort(404)?)
        .await?
        .filter(|dropbox| dropbox.user_id == Some(user.id))
        .or_abort(404)?;
    dropboxes::remove(dropbox, &store).await?;

    toast::success(locale::text().dropbox_deleted)?;

    Ok(Redirect::back())
}
