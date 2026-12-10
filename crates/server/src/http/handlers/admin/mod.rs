pub mod accounts;
pub mod overview;
pub mod report_resolutions;
pub mod reports;
pub mod share_batches;
pub mod share_holds;
pub mod shares;
pub mod suspensions;

use serde_json::{Value, json};

use crate::models::{Report, Share};

/// What waits for an admin, which every admin page's header shows: reports nobody has dealt with,
/// and shares held from downloading.
pub async fn attention() -> laravel::Result<Value> {
    Ok(json!({
        "openReports": Report::query().filter(Report::resolved_at.is_null()).count().await?,
        "heldShares": Share::query().filter(Share::held_at.is_not_null()).count().await?,
    }))
}
