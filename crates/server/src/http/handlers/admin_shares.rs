use laravel::model::update;
use laravel::prelude::*;

use crate::http::toast;
use crate::locale;
use crate::models::{Report, Share, share_id};
use crate::services::ObjectStore;
use crate::shares;

/// Deletes a share, even a held one, and resolves its reports, clearing their links.
pub async fn destroy(Params(id): Params<String>, store: Inject<ObjectStore>) -> laravel::Result<Redirect> {
    let share = Share::find(share_id::decode(&id).or_abort(404)?).await?.or_abort(404)?;
    let id = share.id;
    shares::purge(share, &store).await?;
    update!(Report::query().filter(Report::share_id.eq(id)).filter(Report::resolved_at.is_null()) {
        resolved_at: Some(laravel::now().timestamp()),
        link: None::<String>,
        passphrase: None::<String>,
        description: None::<String>,
        reporter_email: None::<String>,
        rights_holder: None::<String>,
        work: None::<String>,
    })
    .await?;

    toast::success(locale::text().admin_share_deleted)?;

    Ok(Redirect::back())
}
