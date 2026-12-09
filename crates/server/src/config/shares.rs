use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Shares {
    /// The token that senders need to create shares. Anyone may create them when it isn't set.
    #[env("ZEROSHARE_UPLOAD_TOKEN")]
    pub upload_token: Option<String>,

    /// The largest encrypted share to accept, in bytes.
    #[env("ZEROSHARE_MAX_SIZE", default = 53_687_091_200)]
    pub max_size: u64,

    /// The longest a share may live, in seconds.
    #[env("ZEROSHARE_MAX_EXPIRY", default = 2_592_000)]
    pub max_expiry: u64,
}
