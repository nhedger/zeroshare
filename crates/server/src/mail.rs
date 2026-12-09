use laravel::mail::Mailable;

use crate::config::Brand;
use crate::locale::Locale;
use crate::models::Dropbox;

/// Tells a dropbox's owner that something arrived, without saying what or linking to it:
/// only the owner's own link can open the dropbox. It's in the language the owner used to create
/// the dropbox.
#[derive(Mailable)]
#[mail(subject = "{subject}")]
pub struct FilesArrived {
    pub subject: String,
    pub heading: String,
    pub intro: String,
    pub expiry: String,
    pub frequency: String,
}

impl FilesArrived {
    pub fn new(dropbox: &Dropbox) -> laravel::Result<Self> {
        let locale = Locale::from_code(&dropbox.locale).unwrap_or_default();
        let text = locale.text();
        let site = site_name();

        Ok(Self {
            subject: text.files_subject.replace("{site}", &site),
            heading: text.files_heading.to_owned(),
            intro: text.files_intro.replace("{site}", &site),
            expiry: text
                .files_expiry
                .replace("{date}", &locale.date_time(dropbox.expires_at)),
            frequency: text.files_frequency.to_owned(),
        })
    }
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

/// The operator's brand name, or zeroshare.
fn site_name() -> String {
    laravel::config()
        .section::<Brand>()
        .props()
        .map_or_else(|| "zeroshare".to_owned(), |brand| brand.name)
}
