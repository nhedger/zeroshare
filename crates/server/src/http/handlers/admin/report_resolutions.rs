use laravel::model::update;
use laravel::prelude::*;

use crate::http::toast;
use crate::locale;
use crate::models::Report;

/// Resolves a report, and clears its link and what the reporter wrote: nobody needs them any more.
pub async fn store(Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let mut report = Report::find(id).await?.or_abort(404)?;
    update!(report {
        resolved_at: Some(laravel::now().timestamp()),
        link: None::<String>,
        passphrase: None::<String>,
        description: None::<String>,
        reporter_email: None::<String>,
        rights_holder: None::<String>,
        work: None::<String>,
    })
    .await?;

    toast::success(locale::text().report_resolved)?;

    Ok(Redirect::back())
}

pub async fn destroy(Params(id): Params<u64>) -> laravel::Result<Redirect> {
    let mut report = Report::find(id).await?.or_abort(404)?;
    update!(report {
        resolved_at: None::<laravel::time::Timestamp>
    })
    .await?;

    toast::success(locale::text().report_reopened)?;

    Ok(Redirect::back())
}
