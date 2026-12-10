//! Counts of what was sent and downloaded each day, and how much was stored, which outlive the
//! shares: expired shares are deleted, so the shares table alone can't say how much was sent last
//! month.

use laravel::db::{self, col, excluded, values};
use laravel::time::{ZonedDateTime, civil::Date, tz::TimeZone};

use crate::models::Share;

const TABLE: &str = "share_stats";

/// One day's sends and downloads, in UTC.
#[derive(Debug, Clone, PartialEq, Eq, db::FromRow, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Day {
    /// Such as `2026-12-20`.
    pub day: String,
    pub shares: i64,
    pub bytes: i64,
    pub by_accounts: i64,
    pub to_dropboxes: i64,
    /// Downloads started, each of a whole share: resuming one doesn't count again.
    pub downloads: i64,
    /// The size of the shares downloads started for, which a download that stops early didn't use up.
    pub downloaded_bytes: i64,
    /// What the bucket held at the day's last hourly count, if one ran.
    pub stored_bytes: Option<i64>,
}

/// The day a moment falls on, in UTC.
pub fn day_of(time: &ZonedDateTime) -> Date {
    time.with_time_zone(TimeZone::UTC).date()
}

/// Counts a share that finished uploading.
pub async fn count_sent(size: i64, by_account: bool, to_dropbox: bool) -> laravel::Result<()> {
    let day = day_of(&laravel::now()).to_string();
    db::table(TABLE)
        .upsert(
            values! {
                day: day,
                shares: 1_i64,
                bytes: size,
                by_accounts: i64::from(by_account),
                to_dropboxes: i64::from(to_dropbox),
            },
            ["day"],
            values! {
                shares: col("share_stats.shares") + excluded("shares"),
                bytes: col("share_stats.bytes") + excluded("bytes"),
                by_accounts: col("share_stats.by_accounts") + excluded("by_accounts"),
                to_dropboxes: col("share_stats.to_dropboxes") + excluded("to_dropboxes"),
            },
        )
        .await?;

    Ok(())
}

/// Counts a download starting.
pub async fn count_download(size: i64) -> laravel::Result<()> {
    let day = day_of(&laravel::now()).to_string();
    db::table(TABLE)
        .upsert(
            values! { day: day, downloads: 1_i64, downloaded_bytes: size },
            ["day"],
            values! {
                downloads: col("share_stats.downloads") + excluded("downloads"),
                downloaded_bytes: col("share_stats.downloaded_bytes") + excluded("downloaded_bytes"),
            },
        )
        .await?;

    Ok(())
}

/// Notes what the bucket holds now as today's storage, replacing an earlier count from today.
pub async fn count_storage() -> laravel::Result<()> {
    let day = day_of(&laravel::now()).to_string();
    let stored = Share::query().sum::<i64>(Share::size).await?.unwrap_or(0);
    db::table(TABLE)
        .upsert(
            values! { day: day, stored_bytes: stored },
            ["day"],
            values! { stored_bytes: excluded("stored_bytes") },
        )
        .await?;

    Ok(())
}

/// Every day from `first` to `last`, both included, oldest first: days without a row count zero.
pub async fn days(first: Date, last: Date) -> laravel::Result<Vec<Day>> {
    let rows: Vec<Day> = db::table(TABLE)
        .filter(col("day").ge(first.to_string()) & col("day").le(last.to_string()))
        .get()
        .await?;

    let mut days = Vec::new();
    let mut date = first;
    while date <= last {
        let key = date.to_string();
        days.push(rows.iter().find(|row| row.day == key).cloned().unwrap_or(Day {
            day: key,
            shares: 0,
            bytes: 0,
            by_accounts: 0,
            to_dropboxes: 0,
            downloads: 0,
            downloaded_bytes: 0,
            stored_bytes: None,
        }));
        date = date.tomorrow()?;
    }

    Ok(days)
}

/// The first day anything was counted, if anything was.
pub async fn counting_since() -> laravel::Result<Option<Date>> {
    let first: Option<Day> = db::table(TABLE).order_by(col("day").asc()).first().await?;

    Ok(first.and_then(|day| day.day.parse().ok()))
}
