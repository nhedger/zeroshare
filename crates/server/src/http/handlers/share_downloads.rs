use std::time::Duration;

use laravel::model::{create, update};
use laravel::prelude::*;
use zeroshare_protocol::{ByteRange, Download};

use super::find_available;
use crate::models::{Share, ShareGrant};
use crate::services::ObjectStore;
use crate::shares::DOWNLOAD_URL_HOURS;

const CHARGE_ATTEMPTS: usize = 5;

#[laravel::input]
pub struct NewDownload {
    range: Option<Range>,
    visit: Option<String>,
}

#[laravel::input]
pub struct Range {
    start: u64,
    end: u64,
}

/// Hands out a URL for the whole content or a range of it, and counts the bytes against the share's
/// limit, except those the same visit already received.
pub async fn store(
    Params(id): Params<String>,
    store: Inject<ObjectStore>,
    request: Request,
) -> laravel::Result<Json<Download>> {
    let share = find_available(&id, &request).await?;
    let input: NewDownload = request.parse()?;
    let size = u64::try_from(share.size)?;
    let requested = input.range.map(|Range { start, end }| ByteRange { start, end });
    let range = requested.unwrap_or(ByteRange { start: 0, end: size });
    if range.start >= range.end || range.end > size {
        laravel::abort!(422, "The range must be within the content, and not empty.");
    }
    if input
        .visit
        .as_ref()
        .is_some_and(|visit| visit.is_empty() || visit.len() > 64)
    {
        laravel::abort!(422, "A visit is named with 1 to 64 characters.");
    }

    let received = match &input.visit {
        Some(visit) => received(&share, visit).await?,
        None => Vec::new(),
    };
    let charge = i64::try_from(range.end - range.start - overlap(range, received))?;
    let bytes_left = charge_for(share.id, charge).await?;
    if let Some(visit) = input.visit {
        create!(ShareGrant {
            share_id: share.id,
            visit,
            start: i64::try_from(range.start)?,
            end: i64::try_from(range.end)?,
        })
        .await?;
    }

    // A download that starts just before the share expires may still finish, and resume, with this
    // URL: the files are kept as long as it works.
    let lifetime = Duration::from_secs(DOWNLOAD_URL_HOURS.unsigned_abs() * 60 * 60);
    let url = match requested {
        // Downloads of everything resume with a range of their own.
        None => store.download_url(&share.object_key, lifetime).await?,
        Some(range) => {
            store
                .range_url(&share.object_key, range.start, range.end, lifetime)
                .await?
        }
    };

    Ok(Json(Download {
        url,
        bytes_left: bytes_left.map(u64::try_from).transpose()?,
    }))
}

/// Counts `charge` bytes against the share's limit, and returns what's left.
async fn charge_for(id: u64, charge: i64) -> laravel::Result<Option<i64>> {
    // Concurrent downloads may change what's left in between, so each update only applies to the
    // amount it read, and tries again with the new one.
    for _ in 0..CHARGE_ATTEMPTS {
        let Some(share) = Share::query().filter(Share::id.eq(id)).first().await? else {
            laravel::abort!(404);
        };
        let Some(left) = share.bytes_left else {
            update!(Share::query().filter(Share::id.eq(id)) { downloaded_bytes += charge }).await?;
            return Ok(None);
        };
        if left < charge {
            laravel::abort!(409, "There aren't enough downloads left for this.");
        }
        let claimed = update!(Share::query().filter(Share::id.eq(id)).filter(Share::bytes_left.eq(left)) {
            downloaded_bytes += charge,
            bytes_left: Some(left - charge),
        })
        .await?;
        if claimed == 1 {
            return Ok(Some(left - charge));
        }
    }

    laravel::abort!(503, "Too many downloads are starting at once. Try again.")
}

/// What this visit received while its URLs still work.
async fn received(share: &Share, visit: &str) -> laravel::Result<Vec<ByteRange>> {
    let since = laravel::now().minus(DOWNLOAD_URL_HOURS.hours()).timestamp();
    let grants = ShareGrant::query()
        .filter(ShareGrant::share_id.eq(share.id))
        .filter(ShareGrant::visit.eq(visit))
        .filter(ShareGrant::created_at.gt(since))
        .get()
        .await?;

    grants
        .into_iter()
        .map(|grant| {
            Ok(ByteRange {
                start: u64::try_from(grant.start)?,
                end: u64::try_from(grant.end)?,
            })
        })
        .collect()
}

/// How many bytes of `range` the `received` ranges cover, which may overlap one another.
fn overlap(range: ByteRange, mut received: Vec<ByteRange>) -> u64 {
    received.sort_by_key(|received| received.start);
    let mut covered = 0;
    let mut reached = range.start;
    for received in received {
        let start = received.start.max(reached);
        let end = received.end.min(range.end);
        if start < end {
            covered += end - start;
            reached = end;
        }
    }

    covered
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(start: u64, end: u64) -> ByteRange {
        ByteRange { start, end }
    }

    #[test]
    fn overlapping_ranges_count_once() {
        assert_eq!(overlap(range(10, 20), vec![]), 0);
        assert_eq!(overlap(range(10, 20), vec![range(0, 5), range(25, 30)]), 0);
        assert_eq!(
            overlap(range(10, 20), vec![range(15, 30), range(0, 12), range(11, 17)]),
            10
        );
        assert_eq!(overlap(range(10, 20), vec![range(12, 14), range(13, 16)]), 4);
    }
}
