//! The languages pages and emails come in, and the server's own text in each.
//!
//! Most pages have an address in each language: English ones have no prefix, and the others start
//! with the language's code, as in `/fr/terms`. Elsewhere, such as on pages people share, a
//! request's language is the one the visitor last picked or visited, kept in a cookie, or else the
//! best match for their browser's `Accept-Language`, or else English. Pages translate their own
//! text in the browser; the server translates only what it sends: flash messages, validation
//! errors, and emails.

mod de;
mod en;
mod es;
mod fr;
mod it;

use laravel::cookie::Cookie;
use laravel::time::{Dates, Timestamp};

/// The cookie that keeps the language the visitor picked.
pub const COOKIE: &str = "locale";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    Fr,
    De,
    Es,
    It,
}

impl Locale {
    pub const ALL: [Locale; 5] = [Locale::En, Locale::Fr, Locale::De, Locale::Es, Locale::It];

    /// The language's ISO 639-1 code, such as `fr`.
    pub fn code(self) -> &'static str {
        match self {
            Locale::En => "en",
            Locale::Fr => "fr",
            Locale::De => "de",
            Locale::Es => "es",
            Locale::It => "it",
        }
    }

    /// The language for a code, such as `fr` or `fr-CH`.
    pub fn from_code(code: &str) -> Option<Self> {
        let language = code.trim().split(['-', '_']).next()?.to_ascii_lowercase();
        Self::ALL.into_iter().find(|locale| locale.code() == language)
    }

    /// What the language's pages start with: nothing for English, and `/fr` for French.
    pub fn prefix(self) -> Option<&'static str> {
        match self {
            Locale::En => None,
            Locale::Fr => Some("/fr"),
            Locale::De => Some("/de"),
            Locale::Es => Some("/es"),
            Locale::It => Some("/it"),
        }
    }

    /// The language a path starts with, and the page it names: `/fr/terms` is the French `/terms`.
    pub fn from_path(path: &str) -> Option<(Self, &str)> {
        Self::ALL
            .into_iter()
            .find_map(|locale| match path.strip_prefix(locale.prefix()?)? {
                "" => Some((locale, "/")),
                page if page.starts_with('/') => Some((locale, page)),
                _ => None,
            })
    }

    /// A page's address in this language, such as `/fr/terms` for `/terms`.
    pub fn localize(self, page: &str) -> String {
        match self.prefix() {
            None => page.to_owned(),
            Some(prefix) if page == "/" => prefix.to_owned(),
            Some(prefix) => format!("{prefix}{page}"),
        }
    }

    /// The cookie that keeps this as the visitor's language.
    pub fn cookie(self) -> Cookie {
        Cookie::new(COOKIE, self.code()).forever()
    }

    /// The best of the languages a browser asks for, in an `Accept-Language` header such as
    /// `fr-CH, fr;q=0.9, en;q=0.8`.
    pub fn negotiate(accept_language: &str) -> Option<Self> {
        let mut wanted: Vec<(f32, Locale)> = accept_language
            .split(',')
            .filter_map(|entry| {
                let mut parts = entry.split(';');
                let locale = Self::from_code(parts.next()?)?;
                let quality = parts
                    .find_map(|part| part.trim().strip_prefix("q="))
                    .map_or(Some(1.0), |q| q.trim().parse().ok())?;
                (quality > 0.0).then_some((quality, locale))
            })
            .collect();
        // A stable sort keeps the browser's order between languages it wants as much.
        wanted.sort_by(|a, b| b.0.total_cmp(&a.0));

        wanted.first().map(|&(_, locale)| locale)
    }

    /// The current request's language, or English outside a request.
    pub fn current() -> Self {
        laravel::context::get::<String>(COOKIE)
            .and_then(|code| Self::from_code(&code))
            .unwrap_or_default()
    }

    /// Makes this the current request's language.
    pub fn apply(self) {
        laravel::context::add(COOKIE, self.code());
    }

    pub fn text(self) -> &'static Text {
        match self {
            Locale::En => &en::TEXT,
            Locale::Fr => &fr::TEXT,
            Locale::De => &de::TEXT,
            Locale::Es => &es::TEXT,
            Locale::It => &it::TEXT,
        }
    }

    /// A date and time in UTC, written the way this language writes them.
    pub fn date_time(self, time: Timestamp) -> String {
        let text = self.text();
        let month = text.months[time.format("%m").parse::<usize>().map_or(0, |month| month - 1)];

        text.date_time
            .replace("{day}", &time.format("%-d"))
            .replace("{month}", month)
            .replace("{year}", &time.format("%Y"))
            .replace("{time}", &time.format("%H:%M"))
    }
}

/// The current request's text.
pub fn text() -> &'static Text {
    Locale::current().text()
}

/// Everything the server writes itself, in one language. Placeholders in braces, such as
/// `{email}`, are filled in where the text is used.
pub struct Text {
    pub page_expired: &'static str,

    pub address_not_allowed: &'static str,
    pub too_many_links: &'static str,
    pub address_no_longer_allowed: &'static str,
    pub account_suspended: &'static str,
    pub wrong_code: &'static str,
    pub link_expired: &'static str,
    /// `{email}`
    pub account_no_longer_allowed: &'static str,
    /// `{email}`
    pub account_not_allowed: &'static str,
    /// `{provider}`
    pub email_unconfirmed: &'static str,
    /// `{provider}`
    pub claim_missing: &'static str,

    pub name_saved: &'static str,
    pub confirm_with_email: &'static str,
    pub account_deleted: &'static str,
    pub admin_account_deleted: &'static str,
    pub admin_account_suspended: &'static str,
    pub admin_account_restored: &'static str,
    pub token_revoked: &'static str,
    pub cli_code_invalid: &'static str,
    pub share_deleted: &'static str,
    pub dropbox_deleted: &'static str,

    /// `{site}`
    pub sign_in_subject: &'static str,
    /// `{minutes}`
    pub sign_in_intro: &'static str,
    /// `{site}`
    pub sign_in_button: &'static str,
    pub sign_in_code: &'static str,
    pub sign_in_ignore: &'static str,

    /// `{site}`
    pub files_subject: &'static str,
    /// `{title}` and `{site}`
    pub files_subject_titled: &'static str,
    pub files_heading: &'static str,
    /// `{site}`
    pub files_intro: &'static str,
    /// `{title}` and `{site}`
    pub files_intro_titled: &'static str,
    /// `{date}`
    pub files_expiry: &'static str,
    pub files_frequency: &'static str,

    /// `{site}`
    pub confirm_subject: &'static str,
    /// `{site}`
    pub confirm_share_intro: &'static str,
    /// `{site}`
    pub confirm_dropbox_intro: &'static str,
    pub confirm_button: &'static str,
    pub confirm_ignore: &'static str,
    /// `{site}`
    pub downloaded_subject: &'static str,
    /// `{title}` and `{site}`
    pub downloaded_subject_titled: &'static str,
    /// `{site}` and `{date}`
    pub downloaded_intro: &'static str,
    /// `{title}`, `{site}` and `{date}`
    pub downloaded_intro_titled: &'static str,
    pub downloaded_last: &'static str,
    /// `{count}`, more than none, and `{date}`
    pub downloaded_left: &'static str,
    /// `{date}`
    pub downloaded_until: &'static str,
    pub downloaded_frequency: &'static str,
    pub email_confirmed_share: &'static str,
    pub email_confirmed_dropbox: &'static str,
    pub confirmation_expired: &'static str,
    /// The link at the foot of emails about downloads and arrivals.
    pub unsubscribe: &'static str,
    pub emails_stopped_share: &'static str,
    pub emails_stopped_dropbox: &'static str,
    pub stop_expired: &'static str,

    /// `{site}`
    pub suspended_subject: &'static str,
    /// `{site}` and `{email}`
    pub suspended_intro: &'static str,
    pub suspended_kept: &'static str,
    /// `{site}`
    pub deleted_subject: &'static str,
    /// `{site}` and `{email}`
    pub deleted_intro: &'static str,
    pub deleted_kept: &'static str,
    /// `{email}`, the operator's
    pub contact: &'static str,
    pub report_subject: &'static str,
    pub report_intro: &'static str,
    pub report_button: &'static str,
    pub report_resolved: &'static str,
    pub report_reopened: &'static str,
    pub share_held: &'static str,
    pub share_released: &'static str,
    pub admin_share_deleted: &'static str,
    /// `{count}`, always more than one
    pub shares_held: &'static str,
    /// `{count}`, always more than one
    pub shares_released: &'static str,
    /// `{count}`, always more than one
    pub admin_shares_deleted: &'static str,
    /// When every share in a batch was deleted meanwhile, such as in another tab.
    pub shares_gone: &'static str,

    pub months: [&'static str; 12],
    /// `{day}`, `{month}`, `{year}` and `{time}`, in UTC.
    pub date_time: &'static str,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_codes_with_or_without_a_region() {
        assert_eq!(Locale::from_code("fr"), Some(Locale::Fr));
        assert_eq!(Locale::from_code("de-CH"), Some(Locale::De));
        assert_eq!(Locale::from_code("ES_mx"), Some(Locale::Es));
        assert_eq!(Locale::from_code("pt-BR"), None);
    }

    #[test]
    fn pages_other_than_english_start_with_their_language() {
        assert_eq!(Locale::from_path("/fr/terms"), Some((Locale::Fr, "/terms")));
        assert_eq!(Locale::from_path("/de"), Some((Locale::De, "/")));
        assert_eq!(Locale::from_path("/terms"), None);
        assert_eq!(Locale::from_path("/french"), None);
        assert_eq!(Locale::from_path("/en/terms"), None);
        assert_eq!(Locale::It.localize("/"), "/it");
        assert_eq!(Locale::Es.localize("/admin/reports"), "/es/admin/reports");
        assert_eq!(Locale::En.localize("/terms"), "/terms");
    }

    #[test]
    fn picks_the_browsers_favourite_language_it_has() {
        assert_eq!(Locale::negotiate("fr-CH, fr;q=0.9, en;q=0.8"), Some(Locale::Fr));
        assert_eq!(Locale::negotiate("pt-BR, it;q=0.7, en;q=0.5"), Some(Locale::It));
        assert_eq!(Locale::negotiate("en;q=0.5, de;q=0.9"), Some(Locale::De));
        assert_eq!(Locale::negotiate("de;q=0, es"), Some(Locale::Es));
        assert_eq!(Locale::negotiate("pt, ja"), None);
        assert_eq!(Locale::negotiate(""), None);
    }

    #[test]
    fn writes_dates_in_each_language() {
        let time: Timestamp = "2026-03-05T14:07:00Z".parse().unwrap();

        assert_eq!(Locale::En.date_time(time), "5 March 2026 at 14:07 UTC");
        assert_eq!(Locale::Fr.date_time(time), "5 mars 2026 à 14:07 UTC");
        assert_eq!(Locale::De.date_time(time), "5. März 2026 um 14:07 UTC");
    }
}
