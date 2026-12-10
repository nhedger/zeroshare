use std::collections::HashMap;

use laravel::db::{self, col};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::ToSpan;
use serde_json::{Value, json};

use crate::config::Shares;
use crate::models::{Dropbox, Share, ShareStatus, User};
use crate::stats;

/// How many days the activity chart covers.
const CHART_DAYS: i64 = 30;

/// How many accounts and addresses the top senders list.
const TOP_SENDERS: u64 = 5;

/// Where each group of share sizes starts, in bytes: under 10 MB, under 100 MB, under 1 GB, under
/// 10 GB, and the rest.
const SIZE_GROUPS: [i64; 5] = [0, 10_000_000, 100_000_000, 1_000_000_000, 10_000_000_000];

/// How the server is used: what needs an admin, what's stored, what was sent and downloaded
/// lately and by whom.
pub async fn show() -> laravel::Result<Page> {
    let now = laravel::now();
    let week_ago = now.minus(7.days()).timestamp();
    let today = stats::day_of(&now);
    let now = now.timestamp();

    // The chart's days, then the week before them for the comparison.
    let mut days = stats::days(today.checked_sub((CHART_DAYS - 1).days())?, today).await?;
    let counting_since = stats::counting_since().await?;
    let week = |offset: usize, count: fn(&stats::Day) -> (i64, i64)| -> (i64, i64) {
        let end = days.len() - offset * 7;
        days[end - 7..end]
            .iter()
            .map(count)
            .fold((0, 0), |(a, b), (c, d)| (a + c, b + d))
    };
    let sent = |day: &stats::Day| (day.shares, day.bytes);
    let downloaded = |day: &stats::Day| (day.downloads, day.downloaded_bytes);
    let (sent_this_week, bytes_this_week) = week(0, sent);
    let (sent_last_week, bytes_last_week) = week(1, sent);
    let (downloads_this_week, downloaded_this_week) = week(0, downloaded);
    let (downloads_last_week, downloaded_last_week) = week(1, downloaded);
    // Last week compares only once it was counted whole.
    let last_week_counted = counting_since.is_some_and(|since| since <= today.checked_sub(13.days()).unwrap_or(today));

    let available = Share::query()
        .filter(Share::status.eq(ShareStatus::Ready))
        .filter(Share::expires_at.gt(now))
        .filter(Share::held_at.is_null());
    let held = Share::query().filter(Share::held_at.is_not_null());
    // Still in the bucket until the hourly clean-up deletes them.
    let expired = Share::query()
        .filter(Share::status.eq(ShareStatus::Ready))
        .filter(Share::expires_at.le(now))
        .filter(Share::held_at.is_null());
    let uploading = Share::query()
        .filter(Share::status.eq(ShareStatus::Uploading))
        .filter(Share::held_at.is_null());
    let mut storage = serde_json::Map::new();
    for (name, query) in [
        ("available", available),
        ("held", held),
        ("expired", expired),
        ("uploading", uploading),
    ] {
        storage.insert(
            name.to_owned(),
            json!({
                "shares": query.clone().count().await?,
                "bytes": query.sum::<i64>(Share::size).await?.unwrap_or(0),
            }),
        );
    }

    let stored_bytes = Share::query().sum::<i64>(Share::size).await?.unwrap_or(0);
    // Today's count may be an hour old.
    if let Some(today) = days.last_mut() {
        today.stored_bytes = Some(stored_bytes);
    }

    let headline = json!({
        "availableShares": storage["available"]["shares"],
        "availableBytes": storage["available"]["bytes"],
        "storedBytes": stored_bytes,
        "sentThisWeek": sent_this_week,
        "bytesThisWeek": bytes_this_week,
        "sentLastWeek": last_week_counted.then_some(sent_last_week),
        "bytesLastWeek": last_week_counted.then_some(bytes_last_week),
        "accounts": User::query().count().await?,
        "newAccountsThisWeek": User::query().filter(User::created_at.gt(week_ago)).count().await?,
    });

    let config = laravel::config();
    let limits = config.section::<Shares>();
    let capacity = json!({
        "downloadsThisWeek": downloads_this_week,
        "downloadedThisWeek": downloaded_this_week,
        "downloadsLastWeek": last_week_counted.then_some(downloads_last_week),
        "downloadedLastWeek": last_week_counted.then_some(downloaded_last_week),
        "sizes": share_sizes().await?,
        "largest": Share::query()
            .filter(Share::status.eq(ShareStatus::Ready))
            .order_by(Share::size.desc())
            .first()
            .await?
            .map(|share| share.size),
        "limit": limits.max_size.max(limits.account_max_size.unwrap_or(0)),
    });

    let this_week: Vec<&stats::Day> = days.iter().rev().take(7).collect();
    let others = json!({
        "verifiedAccounts": User::query().filter(User::email_verified_at.is_not_null()).count().await?,
        "liveDropboxes": Dropbox::query().filter(Dropbox::expires_at.gt(now)).count().await?,
        "byAccountsThisWeek": this_week.iter().map(|day| day.by_accounts).sum::<i64>(),
        "toDropboxesThisWeek": this_week.iter().map(|day| day.to_dropboxes).sum::<i64>(),
    });

    let top_senders = json!({
        "accounts": top_accounts(week_ago).await?,
        "addresses": top_addresses(week_ago).await?,
    });

    Ok(inertia::render(
        "admin/Overview",
        props! {
            headline,
            days,
            countingSince => counting_since.map(|day| day.to_string()),
            storage,
            capacity,
            topSenders => top_senders,
            others,
        },
    ))
}

/// How many uploaded shares, and how many bytes, fall in each of the size groups.
async fn share_sizes() -> laravel::Result<Vec<Value>> {
    let mut groups = Vec::new();
    for (index, &from) in SIZE_GROUPS.iter().enumerate() {
        let to = SIZE_GROUPS.get(index + 1).copied();
        let query = Share::query()
            .filter(Share::status.eq(ShareStatus::Ready))
            .filter(Share::size.ge(from))
            .when_some(to, |query, to| query.filter(Share::size.lt(to)));
        groups.push(json!({
            "from": from,
            "to": to,
            "shares": query.clone().count().await?,
            "bytes": query.sum::<i64>(Share::size).await?.unwrap_or(0),
        }));
    }

    Ok(groups)
}

#[derive(db::FromRow)]
struct AccountSends {
    user_id: i64,
    shares: i64,
    bytes: i64,
}

#[derive(db::FromRow)]
struct AddressSends {
    sender_ip: String,
    shares: i64,
    bytes: i64,
}

/// The accounts that sent the most in the last week, among the shares still stored.
async fn top_accounts(since: laravel::time::Timestamp) -> laravel::Result<Vec<Value>> {
    let rows: Vec<AccountSends> = db::table("shares")
        .select((
            "user_id",
            col("*").count().alias("shares"),
            col("size").sum().alias("bytes"),
        ))
        .filter(col("user_id").is_not_null() & col("created_at").gt(since))
        .group_by(["user_id"])
        .order_by(col("*").count().desc())
        .limit(TOP_SENDERS)
        .get()
        .await?;
    let ids: Vec<u64> = rows.iter().filter_map(|row| u64::try_from(row.user_id).ok()).collect();
    let emails: HashMap<u64, String> = User::query()
        .filter(User::id.is_in(&ids))
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user.email))
        .collect();

    Ok(rows
        .into_iter()
        .filter_map(|row| {
            let id = u64::try_from(row.user_id).ok()?;
            Some(json!({ "id": id, "email": emails.get(&id)?, "shares": row.shares, "bytes": row.bytes }))
        })
        .collect())
}

/// The addresses that sent the most in the last week, among the shares still stored.
async fn top_addresses(since: laravel::time::Timestamp) -> laravel::Result<Vec<Value>> {
    let rows: Vec<AddressSends> = db::table("shares")
        .select((
            "sender_ip",
            col("*").count().alias("shares"),
            col("size").sum().alias("bytes"),
        ))
        .filter(col("sender_ip").is_not_null() & col("created_at").gt(since))
        .group_by(["sender_ip"])
        .order_by(col("*").count().desc())
        .limit(TOP_SENDERS)
        .get()
        .await?;

    Ok(rows
        .into_iter()
        .map(|row| json!({ "ip": row.sender_ip, "shares": row.shares, "bytes": row.bytes }))
        .collect())
}
