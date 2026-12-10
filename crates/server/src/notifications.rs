//! Emails to senders and dropbox owners, which go only to addresses that were confirmed: the
//! sender's own account's, or one whose owner opened the link the server sent it.

use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::time::{Timestamp, ToSpan};
use laravel::url;

use crate::accounts::Sender;
use crate::config::Accounts;
use crate::http::handlers::{api, email_confirmations, unsubscriptions};
use crate::locale::Locale;
use crate::mail::{ConfirmEmail, FilesDownloaded};
use crate::models::{Dropbox, Share, User, share_id};

/// At most one email an hour per share, so that downloads can't flood the sender's inbox.
const NOTIFY_HOURS: i64 = 1;

/// Confirmation emails an address may get in an hour, whoever asks for them.
const CONFIRMATIONS_PER_HOUR: u32 = 5;

/// What an address is confirmed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Share(u64),
    Dropbox(u64),
}

impl Target {
    /// The target named by a confirmation link's path, such as `shares` and an encoded ID.
    pub fn from_path(kind: &str, id: &str) -> Option<Self> {
        let id = share_id::decode(id)?;
        match kind {
            "shares" => Some(Self::Share(id)),
            "dropboxes" => Some(Self::Dropbox(id)),
            _ => None,
        }
    }

    fn path(self) -> laravel::Result<(&'static str, String)> {
        Ok(match self {
            Self::Share(id) => ("shares", share_id::encode(id)?),
            Self::Dropbox(id) => ("dropboxes", share_id::encode(id)?),
        })
    }
}

/// Whether the sender may ask for emails at all, which the operator may keep to accounts.
pub fn may_notify(sender: &Sender) -> bool {
    !laravel::config().section::<Accounts>().notifications_need_account || !matches!(sender, Sender::Anyone)
}

/// Whether the address is the sending account's own, which was proven when it signed in.
pub async fn is_senders_own(sender: &Sender, email: &str) -> laravel::Result<bool> {
    let Some(user_id) = sender.user_id() else {
        return Ok(false);
    };

    Ok(User::find(user_id)
        .await?
        .is_some_and(|user| user.email.eq_ignore_ascii_case(email)))
}

/// The address a sender asked to be emailed at, if any, and whether it's already confirmed.
///
/// Answers `403` where only accounts may ask, and `429` when the address has had enough
/// confirmation emails for now.
pub async fn requested(email: Option<String>, sender: &Sender) -> laravel::Result<Option<(String, bool)>> {
    let Some(email) = email.filter(|email| !email.is_empty()) else {
        return Ok(None);
    };
    if !may_notify(sender) {
        laravel::abort!(403, "Only accounts may ask for emails on this server.");
    }
    if is_senders_own(sender, &email).await? {
        return Ok(Some((email, true)));
    }
    if !may_ask(&email).await? {
        laravel::abort!(
            429,
            "This address got several confirmation emails already. Try again later."
        );
    }

    Ok(Some((email, false)))
}

/// Counts a confirmation email against the address, and says whether it may have one more.
pub async fn may_ask(email: &str) -> laravel::Result<bool> {
    let attempt = rate_limit::attempt(
        &format!("confirm-email:{}", email.to_lowercase()),
        Limit::per_hour(CONFIRMATIONS_PER_HOUR),
    )
    .await?;

    Ok(attempt.is_ok())
}

/// Emails a link that confirms the address for the target. It works until the target expires.
pub fn ask(target: Target, email: &str, expires_at: Timestamp, locale: Locale) -> laravel::Result<()> {
    let url = url::temporary_signed_route(email_confirmations::show, expires_at, target.path()?)?;
    // Sent without the queue, so that servers need no worker.
    laravel::mail::to(email).send_background(ConfirmEmail::new(url, target, locale))?;

    Ok(())
}

/// The links in each email that stop them: one to a page that asks first, and one that mail
/// clients post to at once. They work until the target expires.
pub fn unsubscribe_urls(target: Target, expires_at: Timestamp) -> laravel::Result<(String, String)> {
    Ok((
        url::temporary_signed_route(unsubscriptions::show, expires_at, target.path()?)?,
        url::temporary_signed_route(api::unsubscriptions::store, expires_at, target.path()?)?,
    ))
}

/// The address that gets emails about the target, while it does.
pub async fn notified(target: Target) -> laravel::Result<Option<String>> {
    let email = match target {
        Target::Share(id) => Share::find(id)
            .await?
            .filter(|share| !share.is_expired())
            .and_then(|share| share.notification_email().map(str::to_owned)),
        Target::Dropbox(id) => Dropbox::find(id)
            .await?
            .filter(|dropbox| !dropbox.is_expired())
            .and_then(|dropbox| dropbox.notification_email().map(str::to_owned)),
    };

    Ok(email)
}

/// Forgets the target's address, so that no more emails go to it, and says whether there was one.
pub async fn stop(target: Target) -> laravel::Result<bool> {
    let now = laravel::now().timestamp();
    let stopped = match target {
        Target::Share(id) => {
            update!(Share::query()
                .filter(Share::id.eq(id))
                .filter(Share::email.is_not_null())
                .filter(Share::expires_at.gt(now)) {
                email: None,
                email_confirmed_at: None,
            })
            .await?
        }
        Target::Dropbox(id) => {
            update!(Dropbox::query()
                .filter(Dropbox::id.eq(id))
                .filter(Dropbox::email.is_not_null())
                .filter(Dropbox::expires_at.gt(now)) {
                email: None,
                email_confirmed_at: None,
            })
            .await?
        }
    };

    Ok(stopped == 1)
}

/// What the confirmation page says it's for, while the target can still be confirmed.
pub async fn pending(target: Target) -> laravel::Result<Option<String>> {
    let email = match target {
        Target::Share(id) => Share::find(id)
            .await?
            .filter(|share| !share.is_expired())
            .and_then(|share| share.email),
        Target::Dropbox(id) => Dropbox::find(id)
            .await?
            .filter(|dropbox| !dropbox.is_expired())
            .and_then(|dropbox| dropbox.email),
    };

    Ok(email)
}

/// Confirms the target's address, and says whether there was one to confirm.
pub async fn confirm(target: Target) -> laravel::Result<bool> {
    let now = laravel::now().timestamp();
    let confirmed = match target {
        Target::Share(id) => {
            update!(Share::query()
                .filter(Share::id.eq(id))
                .filter(Share::email.is_not_null())
                .filter(Share::expires_at.gt(now)) {
                email_confirmed_at: Some(now),
            })
            .await?
        }
        Target::Dropbox(id) => {
            update!(Dropbox::query()
                .filter(Dropbox::id.eq(id))
                .filter(Dropbox::email.is_not_null())
                .filter(Dropbox::expires_at.gt(now)) {
                email_confirmed_at: Some(now),
            })
            .await?
        }
    };

    Ok(confirmed == 1)
}

/// Emails the sender that their share was downloaded, unless they asked for no email, haven't
/// confirmed it, or were told recently.
pub async fn share_downloaded(share_id: u64) -> laravel::Result<()> {
    let Some(share) = Share::find(share_id).await? else {
        return Ok(());
    };
    let Some(email) = share.notification_email().map(str::to_owned) else {
        return Ok(());
    };

    // Claiming the notification in the UPDATE itself keeps concurrent downloads from sending two...
    let quiet_since = laravel::now().minus(NOTIFY_HOURS.hours()).timestamp();
    let claimed = update!(Share::query()
        .filter(Share::id.eq(share.id))
        .filter(Share::notified_at.is_null() | Share::notified_at.le(quiet_since)) {
        notified_at: Some(laravel::now().timestamp()),
    })
    .await?;
    if claimed == 1 {
        laravel::mail::to(email.as_str()).send_background(FilesDownloaded::new(&share)?)?;
    }

    Ok(())
}
