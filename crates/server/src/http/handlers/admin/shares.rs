use std::collections::HashMap;

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::toast;
use crate::locale;
use crate::models::{Report, Share, ShareStatus, User, share_id};
use crate::services::ObjectStore;
use crate::shares;

const PER_PAGE: u64 = 25;

#[laravel::query]
pub struct Search {
    #[validate(max_length(254))]
    search: Option<String>,
    /// Only shares uploaded from this address, exactly.
    #[validate(max_length(45))]
    ip: Option<String>,
    /// Only held shares.
    held: Option<bool>,
}

/// Every share on the server, newest first, with what the server knows of it, such as the address it
/// was uploaded from: never its files or whether it has a passphrase, which only its link holds. The
/// search matches a title, a sender's address, an IP address or a share's ID.
pub async fn index(Query(Search { search, ip, held }): Query<Search>) -> laravel::Result<Page> {
    let search = search
        .map(|search| search.trim().to_owned())
        .filter(|search| !search.is_empty());
    let ip = ip.map(|ip| ip.trim().to_owned()).filter(|ip| !ip.is_empty());
    let matching = match search.as_deref() {
        Some(search) => Some(matching(search).await?),
        None => None,
    };
    let shares = Share::query()
        .when_some(matching, |query, matching| query.filter(matching))
        .when_some(ip.clone(), |query, ip| query.filter(Share::sender_ip.eq(ip)))
        .when(held == Some(true), |query| query.filter(Share::held_at.is_not_null()))
        .order_by(Share::created_at.desc())
        .order_by(Share::id.desc())
        .paginate(PER_PAGE)
        .await?
        .with_query_string();

    let sender_ids: Vec<u64> = shares.items().iter().filter_map(|share| share.user_id).collect();
    let senders: HashMap<u64, User> = User::query()
        .filter(User::id.is_in(&sender_ids))
        .get()
        .await?
        .into_iter()
        .map(|user| (user.id, user))
        .collect();

    let shares = shares.map(|share| summary(&share, share.user_id.and_then(|id| senders.get(&id))));

    let held = held == Some(true);

    Ok(inertia::render("admin/Shares", props! { shares, search, ip, held }))
}

async fn matching(search: &str) -> laravel::Result<db::Condition> {
    let senders = User::query()
        .filter(User::email.contains(search))
        .pluck(User::id)
        .await?;
    let mut conditions = vec![
        Share::title.contains(search),
        Share::sender_ip.contains(search),
        Share::user_id.is_in(senders),
    ];
    if let Some(id) = share_id::decode(search) {
        conditions.push(Share::id.eq(id));
    }

    Ok(db::any(conditions))
}

/// Deletes a share, even a held one, and resolves its reports, clearing their links.
pub async fn destroy(Params(id): Params<String>, store: Inject<ObjectStore>) -> laravel::Result<Redirect> {
    let share = Share::find(share_id::decode(&id).or_abort(404)?).await?.or_abort(404)?;
    delete(share, &store).await?;

    toast::success(locale::text().admin_share_deleted)?;

    Ok(Redirect::back())
}

/// Deletes a share and resolves its open reports: with the share gone, there's nothing left to act on.
pub(super) async fn delete(share: Share, store: &ObjectStore) -> laravel::Result<()> {
    let id = share.id;
    shares::purge(share, store).await?;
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

    Ok(())
}

fn summary(share: &Share, sender: Option<&User>) -> Value {
    json!({
        "id": share_id::encode(share.id).ok(),
        "title": share.title,
        "status": status(share),
        "size": share.size,
        "downloads": share.downloads,
        "maxDownloads": share.max_downloads,
        "toDropbox": share.dropbox_id.is_some(),
        "senderIp": share.sender_ip,
        "sender": sender.map(|user| json!({ "id": user.id, "email": user.email })),
        "createdAt": share.created_at.to_string(),
        "expiresAt": share.expires_at.to_string(),
    })
}

fn status(share: &Share) -> &'static str {
    if share.status == ShareStatus::Uploading {
        "uploading"
    } else if share.held_at.is_some() {
        "held"
    } else if share.is_expired() {
        "expired"
    } else if share.downloads_left() == Some(0) {
        "usedUp"
    } else {
        "available"
    }
}
