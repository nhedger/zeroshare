use laravel::auth::Auth;
use laravel::inertia::{self, Page, props};
use serde_json::{Value, json};

use crate::models::{Share, User, share_id};

/// What was sent. The browser keeps its own sends, with their links and names; for a signed-in
/// account, the server adds what the account sent from anywhere, without either.
pub async fn show(auth: Auth<User>) -> laravel::Result<Page> {
    let shares = match auth.user().await? {
        Some(user) => Some(
            Share::query()
                .filter(Share::user_id.eq(user.id))
                .filter(Share::cleared_at.is_null())
                .order_by(Share::created_at.desc())
                .get()
                .await?
                .into_iter()
                .filter(Share::is_available)
                .map(|share| {
                    Ok(json!({
                        "id": share_id::encode(share.id)?,
                        "title": share.title,
                        "size": share.size,
                        "downloads": share.downloads(),
                        "maxDownloads": share.max_downloads,
                        "sentAt": share.created_at.to_string(),
                        "expiresAt": share.expires_at.to_string(),
                    }))
                })
                .collect::<laravel::Result<Vec<Value>>>()?,
        ),
        None => None,
    };

    Ok(inertia::render("History", props! { shares }))
}
