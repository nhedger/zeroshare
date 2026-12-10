use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::accounts;
use crate::http::toast;
use crate::locale;
use crate::mail::AccountDeleted;
use crate::models::{ApiToken, Dropbox, Share, ShareStatus, User, share_id};
use crate::services::ObjectStore;

const PER_PAGE: u64 = 25;

#[laravel::query]
pub struct Search {
    #[validate(max_length(254))]
    search: Option<String>,
}

/// Every account, newest first, or those whose address or name contains the search.
pub async fn index(Query(Search { search }): Query<Search>) -> laravel::Result<Page> {
    let search = search
        .map(|search| search.trim().to_owned())
        .filter(|search| !search.is_empty());
    let accounts = User::query()
        .when_some(search.as_deref(), |query, search| {
            query.filter(db::any([User::email.contains(search), User::name.contains(search)]))
        })
        .order_by(User::id.desc())
        .paginate(PER_PAGE)
        .await?
        .with_query_string()
        .map(|user| summary(&user));

    Ok(inertia::render("admin/Accounts", props! { accounts, search }))
}

/// An account with what it has now: its shares, dropboxes and tokens.
pub async fn show(Params(id): Params<u64>) -> laravel::Result<Page> {
    let user = User::find(id).await?.or_abort(404)?;
    let now = laravel::now().timestamp();

    let shares: Vec<Value> = Share::query()
        .filter(Share::user_id.eq(user.id))
        .filter(Share::status.eq(ShareStatus::Ready))
        .filter(Share::expires_at.gt(now))
        .order_by(Share::created_at.desc())
        .get()
        .await?
        .into_iter()
        .map(|share| {
            json!({
                "id": share_id::encode(share.id).ok(),
                "title": share.title,
                "size": share.size,
                "downloads": share.downloads,
                "maxDownloads": share.max_downloads,
                "toDropbox": share.dropbox_id.is_some(),
                "createdAt": share.created_at.to_string(),
                "expiresAt": share.expires_at.to_string(),
            })
        })
        .collect();

    let mut dropboxes = Vec::new();
    for dropbox in Dropbox::query()
        .filter(Dropbox::user_id.eq(user.id))
        .filter(Dropbox::expires_at.gt(now))
        .order_by(Dropbox::created_at.desc())
        .get()
        .await?
    {
        let uploads = Share::query().filter(Share::dropbox_id.eq(dropbox.id));
        dropboxes.push(json!({
            "id": share_id::encode(dropbox.id)?,
            "title": dropbox.title,
            "uploads": uploads.count().await?,
            "size": uploads.sum::<i64>(Share::size).await?.unwrap_or(0),
            "notifies": dropbox.notification_email().is_some(),
            "createdAt": dropbox.created_at.to_string(),
            "expiresAt": dropbox.expires_at.to_string(),
        }));
    }

    let tokens: Vec<Value> = ApiToken::query()
        .filter(ApiToken::user_id.eq(user.id))
        .order_by(ApiToken::created_at.desc())
        .get()
        .await?
        .into_iter()
        .map(|token| {
            json!({
                "name": token.name,
                "createdAt": token.created_at.to_string(),
                "lastUsedAt": token.last_used_at.map(|at| at.to_string()),
            })
        })
        .collect();

    Ok(inertia::render(
        "admin/Account",
        props! {
            account => summary(&user),
            shares,
            dropboxes,
            tokens,
        },
    ))
}

/// Deletes an account with everything it sent, and emails its owner. Admins stay until `admin:revoke`.
pub async fn destroy(Params(id): Params<u64>, store: Inject<ObjectStore>) -> laravel::Result<Redirect> {
    let user = User::find(id).await?.or_abort(404)?;
    laravel::abort_if(user.is_admin, 403)?;
    let (to, email) = (laravel::mail::to(&user), AccountDeleted::new(&user));
    accounts::remove(user, &store).await?;
    to.send_background(email)?;

    toast::success(locale::text().admin_account_deleted)?;

    Ok(Redirect::to("/admin/accounts"))
}

pub fn summary(user: &User) -> Value {
    json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "avatar": user.avatar_url(),
        "provider": user.provider,
        "verified": user.email_verified_at.is_some(),
        "isAdmin": user.is_admin,
        "suspendedAt": user.suspended_at.map(|at| at.to_string()),
        "createdAt": user.created_at.to_string(),
    })
}
