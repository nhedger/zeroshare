use laravel::config::Section;
use serde::Serialize;

#[derive(Debug, Clone, Section)]
pub struct Shares {
    /// The token that senders need to create shares. Anyone may create them when it isn't set.
    #[env("ZEROSHARE_UPLOAD_TOKEN")]
    pub upload_token: Option<String>,

    /// The largest encrypted share that someone without an account may send, in bytes.
    #[env("ZEROSHARE_MAX_SIZE", default = 50_000_000_000)]
    pub max_size: u64,

    /// The longest that a share or dropbox made without an account may live, in seconds.
    #[env("ZEROSHARE_MAX_EXPIRY", default = 2_592_000)]
    pub max_expiry: u64,

    /// The largest share for signed-in accounts and the upload token, in bytes. Guests' limit
    /// when it isn't set.
    #[env("ZEROSHARE_ACCOUNT_MAX_SIZE")]
    pub account_max_size: Option<u64>,

    /// The longest lifetime for signed-in accounts and the upload token, in seconds. Guests' limit
    /// when it isn't set.
    #[env("ZEROSHARE_ACCOUNT_MAX_EXPIRY")]
    pub account_max_expiry: Option<u64>,
}

/// How large a share may be and how long it, or a dropbox, may live.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    pub max_size: u64,
    pub max_expiry: u64,
}

impl Shares {
    /// The limits for people without an account.
    pub fn guest_limits(&self) -> Limits {
        Limits {
            max_size: self.max_size,
            max_expiry: self.max_expiry,
        }
    }

    /// The limits for signed-in accounts, and for whoever has the upload token.
    pub fn account_limits(&self) -> Limits {
        Limits {
            max_size: self.account_max_size.unwrap_or(self.max_size),
            max_expiry: self.account_max_expiry.unwrap_or(self.max_expiry),
        }
    }
}
