use laravel::mail::{Mailable, Message};
use laravel::prelude::*;
use laravel::view::view;
use serde::Serialize;

use crate::config::{Accounts, Brand};
use crate::locale::{Locale, Text};
use crate::models::{Dropbox, Share, User};
use crate::notifications::{self, Target};

/// Tells a dropbox's owner that something arrived in it, named by its title if it has one, without
/// saying what or linking to it: only the owner's own link can open the dropbox. It's in the language the owner used to create
/// the dropbox.
#[derive(Serialize)]
pub struct FilesArrived {
    pub subject: String,
    pub heading: String,
    pub intro: String,
    pub expiry: String,
    pub frequency: String,
    pub unsubscribe: String,
    pub unsubscribe_url: String,
    #[serde(skip)]
    pub one_click_url: String,
}

impl FilesArrived {
    pub fn new(dropbox: &Dropbox) -> laravel::Result<Self> {
        let locale = Locale::from_code(&dropbox.locale).unwrap_or_default();
        let text = locale.text();
        let site = site_name();
        let (unsubscribe_url, one_click_url) =
            notifications::unsubscribe_urls(Target::Dropbox(dropbox.id), dropbox.expires_at)?;

        Ok(Self {
            subject: titled(
                text.files_subject,
                text.files_subject_titled,
                dropbox.title.as_deref(),
                &site,
            ),
            heading: text.files_heading.to_owned(),
            intro: titled(
                text.files_intro,
                text.files_intro_titled,
                dropbox.title.as_deref(),
                &site,
            ),
            expiry: text
                .files_expiry
                .replace("{date}", &locale.date_time(dropbox.expires_at)),
            frequency: text.files_frequency.to_owned(),
            unsubscribe: text.unsubscribe.to_owned(),
            unsubscribe_url,
            one_click_url,
        })
    }
}

impl Mailable for FilesArrived {
    fn build(&self) -> laravel::Result<Message> {
        Ok(unsubscribable(
            Message::new()
                .subject(&self.subject)
                .view(view("mail.files-arrived", self)),
            &self.one_click_url,
        ))
    }
}

/// Asks someone to confirm that they want emails about a share or a dropbox, in the language of the
/// page that asked. Nothing else is sent to the address until they do.
#[derive(Mailable)]
#[mail(subject = "{subject}")]
pub struct ConfirmEmail {
    pub url: String,
    pub subject: String,
    pub intro: String,
    pub button: String,
    pub ignore: String,
}

impl ConfirmEmail {
    pub fn new(url: String, target: Target, locale: Locale) -> Self {
        let text = locale.text();
        let site = site_name();
        let intro = match target {
            Target::Share(_) => text.confirm_share_intro,
            Target::Dropbox(_) => text.confirm_dropbox_intro,
        };

        Self {
            url,
            subject: text.confirm_subject.replace("{site}", &site),
            intro: intro.replace("{site}", &site),
            button: text.confirm_button.to_owned(),
            ignore: text.confirm_ignore.to_owned(),
        }
    }
}

/// Tells a sender that their share was downloaded, without saying by whom or linking to it. It's
/// in the language they sent it in.
#[derive(Serialize)]
pub struct FilesDownloaded {
    pub subject: String,
    pub intro: String,
    pub remaining: String,
    pub frequency: String,
    pub unsubscribe: String,
    pub unsubscribe_url: String,
    #[serde(skip)]
    pub one_click_url: String,
}

impl FilesDownloaded {
    pub fn new(share: &Share) -> laravel::Result<Self> {
        let locale = Locale::from_code(&share.locale).unwrap_or_default();
        let text = locale.text();
        let site = site_name();
        let (unsubscribe_url, one_click_url) =
            notifications::unsubscribe_urls(Target::Share(share.id), share.expires_at)?;
        let intro = match &share.title {
            Some(title) => text.downloaded_intro_titled.replace("{title}", title),
            None => text.downloaded_intro.to_owned(),
        };
        let expiry = locale.date_time(share.expires_at);
        let remaining = match share.downloads_left() {
            Some(0) => text.downloaded_last.to_owned(),
            Some(left) => text
                .downloaded_left
                .replace("{count}", &left.to_string())
                .replace("{date}", &expiry),
            None => text.downloaded_until.replace("{date}", &expiry),
        };

        Ok(Self {
            subject: titled(
                text.downloaded_subject,
                text.downloaded_subject_titled,
                share.title.as_deref(),
                &site,
            ),
            intro: intro
                .replace("{site}", &site)
                .replace("{date}", &locale.date_time(laravel::now().timestamp())),
            remaining,
            frequency: text.downloaded_frequency.to_owned(),
            unsubscribe: text.unsubscribe.to_owned(),
            unsubscribe_url,
            one_click_url,
        })
    }
}

impl Mailable for FilesDownloaded {
    fn build(&self) -> laravel::Result<Message> {
        Ok(unsubscribable(
            Message::new()
                .subject(&self.subject)
                .view(view("mail.files-downloaded", self)),
            &self.one_click_url,
        ))
    }
}

/// Lets mail clients offer their own unsubscribe button, which posts to the link at once (RFC 8058).
fn unsubscribable(message: Message, one_click_url: &str) -> Message {
    message
        .header("List-Unsubscribe", format!("<{one_click_url}>"))
        .header("List-Unsubscribe-Post", "List-Unsubscribe=One-Click")
}

/// The link and code that sign someone in, and create their account the first time, in the
/// language of the page they asked from.
#[derive(Mailable)]
#[mail(subject = "{subject}")]
pub struct SignInLink {
    pub url: String,
    pub code: String,
    pub subject: String,
    pub intro: String,
    pub button: String,
    pub code_prompt: String,
    pub ignore: String,
}

impl SignInLink {
    pub fn new(url: String, code: String, minutes: i64) -> Self {
        let text = Locale::current().text();
        let site = site_name();

        Self {
            url,
            code,
            subject: text.sign_in_subject.replace("{site}", &site),
            intro: text.sign_in_intro.replace("{minutes}", &minutes.to_string()),
            button: text.sign_in_button.replace("{site}", &site),
            code_prompt: text.sign_in_code.to_owned(),
            ignore: text.sign_in_ignore.to_owned(),
        }
    }
}

/// Tells someone that an admin suspended their account, in the language they last signed in with.
#[derive(Mailable)]
#[mail(subject = "{subject}")]
pub struct AccountSuspended {
    pub subject: String,
    pub intro: String,
    pub kept: String,
    pub contact: Option<String>,
}

impl AccountSuspended {
    pub fn new(user: &User) -> Self {
        let text = user_locale(user).text();
        let site = site_name();

        Self {
            subject: text.suspended_subject.replace("{site}", &site),
            intro: text
                .suspended_intro
                .replace("{site}", &site)
                .replace("{email}", &user.email),
            kept: text.suspended_kept.to_owned(),
            contact: contact(text),
        }
    }
}

/// Tells someone that an admin deleted their account, in the language they last signed in with.
#[derive(Mailable)]
#[mail(subject = "{subject}")]
pub struct AccountDeleted {
    pub subject: String,
    pub intro: String,
    pub kept: String,
    pub contact: Option<String>,
}

impl AccountDeleted {
    pub fn new(user: &User) -> Self {
        let text = user_locale(user).text();
        let site = site_name();

        Self {
            subject: text.deleted_subject.replace("{site}", &site),
            intro: text
                .deleted_intro
                .replace("{site}", &site)
                .replace("{email}", &user.email),
            kept: text.deleted_kept.to_owned(),
            contact: contact(text),
        }
    }
}

/// Tells the operator that a share was reported, without the link: they read it in the admin panel.
/// It's in the language the first admin last signed in with.
#[derive(Mailable)]
#[mail(subject = "{subject}")]
pub struct ShareReported {
    pub url: String,
    pub subject: String,
    pub intro: String,
    pub button: String,
}

impl ShareReported {
    pub async fn new() -> laravel::Result<Self> {
        let admin = User::query()
            .filter(User::is_admin.eq(true))
            .order_by(User::id)
            .first()
            .await?;
        let text = admin.as_ref().map(user_locale).unwrap_or_default().text();
        let site = site_name();

        Ok(Self {
            url: route!(crate::http::handlers::admin::reports::index)?,
            subject: text.report_subject.replace("{site}", &site),
            intro: text.report_intro.replace("{site}", &site),
            button: text.report_button.to_owned(),
        })
    }
}

fn user_locale(user: &User) -> Locale {
    user.locale.as_deref().and_then(Locale::from_code).unwrap_or_default()
}

/// Where to write to the operator, if they gave an address.
fn contact(text: &Text) -> Option<String> {
    let config = laravel::config();
    let email = config.section::<Accounts>().contact_email.clone()?;

    Some(text.contact.replace("{email}", &email))
}

/// A text with the site's name, in its titled form when there's a title. The title goes in last,
/// since it's the sender's own text.
fn titled(untitled: &str, with_title: &str, title: Option<&str>, site: &str) -> String {
    match title {
        Some(title) => with_title.replace("{site}", site).replace("{title}", title),
        None => untitled.replace("{site}", site),
    }
}

/// The operator's brand name, or zeroshare.
fn site_name() -> String {
    laravel::config()
        .section::<Brand>()
        .props()
        .map_or_else(|| "zeroshare".to_owned(), |brand| brand.name)
}
