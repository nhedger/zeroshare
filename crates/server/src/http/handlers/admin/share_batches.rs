use laravel::model::update;
use laravel::prelude::*;

use super::shares;
use crate::http::toast;
use crate::locale;
use crate::models::{Share, share_id};
use crate::services::ObjectStore;

#[laravel::input]
#[validate(authenticated)]
pub struct ShareBatch {
    #[validate(required, one_of("hold", "release", "delete"))]
    action: String,
    /// A page of shares at most.
    #[validate(min_items(1), max_items(100))]
    ids: Vec<String>,
}

/// Holds, releases or deletes several shares at once, as their own pages would one by one. Shares
/// that are gone by now, such as ones deleted in another tab, are skipped.
pub async fn store(store: Inject<ObjectStore>, Valid(batch): Valid<ShareBatch>) -> laravel::Result<Redirect> {
    let ids: Vec<u64> = batch.ids.iter().filter_map(|id| share_id::decode(id)).collect();
    let found = Share::query().filter(Share::id.is_in(&ids)).get().await?;
    let count = found.len();
    let text = locale::text();
    if count == 0 {
        toast::success(text.shares_gone)?;
        return Ok(Redirect::back());
    }

    let message = match batch.action.as_str() {
        "hold" => {
            update!(Share::query().filter(Share::id.is_in(&ids)).filter(Share::held_at.is_null()) {
                held_at: Some(laravel::now().timestamp())
            })
            .await?;
            one_or_many(count, text.share_held, text.shares_held)
        }
        "release" => {
            update!(Share::query().filter(Share::id.is_in(&ids)) {
                held_at: None::<laravel::time::Timestamp>
            })
            .await?;
            one_or_many(count, text.share_released, text.shares_released)
        }
        _ => {
            for share in found {
                shares::delete(share, &store).await?;
            }
            one_or_many(count, text.admin_share_deleted, text.admin_shares_deleted)
        }
    };
    toast::success(&message)?;

    Ok(Redirect::back())
}

/// The message for one share, or the one that counts several.
fn one_or_many(count: usize, one: &str, many: &str) -> String {
    if count == 1 {
        one.to_owned()
    } else {
        many.replace("{count}", &count.to_string())
    }
}
