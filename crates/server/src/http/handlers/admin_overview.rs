use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::json;

use crate::models::{ApiToken, Dropbox, Share, ShareStatus, User};

/// How the server is used: accounts, what's stored now, and what was sent lately.
pub async fn show() -> laravel::Result<Page> {
    let now = laravel::now();
    let (day_ago, week_ago) = (now.minus(24.hours()).timestamp(), now.minus(7.days()).timestamp());
    let now = now.timestamp();

    let live = Share::query()
        .filter(Share::status.eq(ShareStatus::Ready))
        .filter(Share::expires_at.gt(now));
    let sent = Share::query().filter(Share::status.eq(ShareStatus::Ready));

    let accounts = json!({
        "total": User::query().count().await?,
        "verified": User::query().filter(User::email_verified_at.is_not_null()).count().await?,
        "suspended": User::query().filter(User::suspended_at.is_not_null()).count().await?,
        "newThisWeek": User::query().filter(User::created_at.gt(week_ago)).count().await?,
        "tokens": ApiToken::query().count().await?,
    });
    let storage = json!({
        "liveShares": live.count().await?,
        "liveBytes": live.sum::<i64>(Share::size).await?.unwrap_or(0),
        // Everything still in the bucket, including expired shares and uploads that the hourly clean-up hasn't removed yet.
        "storedBytes": Share::query().sum::<i64>(Share::size).await?.unwrap_or(0),
        "uploading": Share::query().filter(Share::status.eq(ShareStatus::Uploading)).count().await?,
        "liveDropboxes": Dropbox::query().filter(Dropbox::expires_at.gt(now)).count().await?,
    });
    let activity = json!({
        "sharesToday": sent.clone().filter(Share::created_at.gt(day_ago)).count().await?,
        "sharesThisWeek": sent.clone().filter(Share::created_at.gt(week_ago)).count().await?,
        "byAccountsThisWeek": sent.clone().filter(Share::created_at.gt(week_ago)).filter(Share::user_id.is_not_null()).count().await?,
        "toDropboxesThisWeek": sent.clone().filter(Share::created_at.gt(week_ago)).filter(Share::dropbox_id.is_not_null()).count().await?,
        "bytesThisWeek": sent.filter(Share::created_at.gt(week_ago)).sum::<i64>(Share::size).await?.unwrap_or(0),
    });

    Ok(inertia::render(
        "admin/Overview",
        props! { accounts, storage, activity },
    ))
}
