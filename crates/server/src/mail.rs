use laravel::mail::Mailable;
use laravel::time::Dates;

use crate::models::Dropbox;

/// Tells a dropbox's owner that something arrived, without saying what or linking to it:
/// only the owner's own link can open the dropbox.
#[derive(Mailable)]
#[mail(subject = "New files in your zeroshare dropbox")]
pub struct FilesArrived {
    pub expires_at: String,
}

impl FilesArrived {
    pub fn new(dropbox: &Dropbox) -> laravel::Result<Self> {
        Ok(Self {
            expires_at: dropbox.expires_at.format("%-d %B %Y at %H:%M UTC").to_string(),
        })
    }
}
