use laravel::config::Section;

/// The reverse proxies in front of the server, whose `X-Forwarded-*` headers give each request's
/// real client address, which shares keep, and scheme.
#[derive(Debug, Clone, Section)]
pub struct Proxies {
    /// IP addresses and networks, separated by commas, such as `10.0.0.0/8, 192.168.1.10`, or `*`
    /// for whichever proxy calls the server. When it's empty, Laravel Cloud's proxy is trusted there,
    /// and no proxy elsewhere.
    #[env("ZEROSHARE_TRUSTED_PROXIES", default = "")]
    pub trusted: String,
}

impl Proxies {
    pub fn list(&self) -> Vec<&str> {
        self.trusted
            .split(',')
            .map(str::trim)
            .filter(|proxy| !proxy.is_empty())
            .collect()
    }
}
