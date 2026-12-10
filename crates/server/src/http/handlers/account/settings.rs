use laravel::auth::Auth;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::invalid;
use serde_json::{Value, json};

use crate::accounts;
use crate::http::toast;
use crate::locale;
use crate::models::{ApiToken, Dropbox, Share, User, share_id};
use crate::services::ObjectStore;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateAccount {
    #[validate(max_length(255))]
    name: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct DeleteAccount {
    #[transform(lowercase)]
    #[validate(required)]
    email: String,
}

/// The account's details, its dropboxes and its tokens.
#[laravel::auth::page(home)]
pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let mut dropboxes = Vec::new();
    for dropbox in Dropbox::query()
        .filter(Dropbox::user_id.eq(user.id))
        .filter(Dropbox::expires_at.gt(laravel::now().timestamp()))
        .order_by(Dropbox::created_at.desc())
        .get()
        .await?
    {
        let uploads = Share::query().filter(Share::dropbox_id.eq(dropbox.id)).count().await?;
        dropboxes.push(json!({
            "id": share_id::encode(dropbox.id)?,
            "title": dropbox.title,
            "uploads": uploads,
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
                "id": token.id,
                "name": token.name,
                "createdAt": token.created_at.to_string(),
                "lastUsedAt": token.last_used_at.map(|at| at.to_string()),
            })
        })
        .collect();

    Ok(inertia::render(
        "Account",
        props! {
            account => json!({
                "name": user.name,
                "email": user.email,
                "provider": user.provider,
            }),
            dropboxes,
            tokens,
        },
    ))
}

pub async fn update(
    Authenticated(mut user): Authenticated<User>,
    Valid(form): Valid<UpdateAccount>,
) -> laravel::Result<Redirect> {
    let name = form
        .name
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty());
    update!(user { name }).await?;

    toast::success(locale::text().name_saved)?;

    Ok(Redirect::back())
}

/// Deletes the account with everything it sent, once its address is typed to confirm.
pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    inertia: Inertia,
    store: Inject<ObjectStore>,
    Valid(form): Valid<DeleteAccount>,
) -> laravel::Result<Redirect> {
    if form.email != user.email {
        invalid!(email => locale::text().confirm_with_email);
    }

    auth.logout().await?;
    inertia.clear_history();
    accounts::remove(user, &store).await?;

    toast::success(locale::text().account_deleted)?;

    Ok(Redirect::to("/"))
}
