use laravel::config::Section;
use serde::Serialize;
use url::Url;

use crate::accent::Accent;

/// An operator's own name and logo for the header. Pages then say they're powered by zeroshare.
#[derive(Debug, Clone, Section)]
pub struct Brand {
    /// The name in the header, and the logo's alternative text.
    #[env("ZEROSHARE_BRAND_NAME")]
    pub name: Option<String>,

    /// The logo's address: an `https` URL, or a `data:image/...` URL. It replaces the name in the
    /// header, and pages may load it from its host.
    #[env("ZEROSHARE_BRAND_LOGO")]
    pub logo: Option<String>,

    /// A logo for dark mode, if the other one doesn't show up on a dark background.
    #[env("ZEROSHARE_BRAND_LOGO_DARK")]
    pub logo_dark: Option<String>,

    /// The color of buttons and links, from which pages work out shades for light and dark mode.
    #[env("ZEROSHARE_ACCENT")]
    pub accent: Option<Accent>,
}

/// What the header shows instead of zeroshare's own name.
#[derive(Debug, Clone, Serialize)]
pub struct BrandProps {
    pub name: String,
    pub logo: Option<String>,
    #[serde(rename = "logoDark")]
    pub logo_dark: Option<String>,
}

impl Brand {
    /// The brand to show, if the operator set a name or a logo that pages can load.
    pub fn props(&self) -> Option<BrandProps> {
        let logo = self.logo.clone().filter(|logo| loadable(logo));
        let name = self.name.clone().filter(|name| !name.trim().is_empty());
        if name.is_none() && logo.is_none() {
            return None;
        }

        Some(BrandProps {
            name: name.unwrap_or_else(|| "zeroshare".to_owned()),
            logo_dark: self
                .logo_dark
                .clone()
                .filter(|logo| loadable(logo))
                .or_else(|| logo.clone()),
            logo,
        })
    }

    /// The hosts that the content security policy must let pages load the logos from.
    pub fn origins(&self) -> Vec<String> {
        [&self.logo, &self.logo_dark]
            .into_iter()
            .flatten()
            .filter_map(|logo| Url::parse(logo).ok())
            .filter(|url| url.scheme() == "https")
            .map(|url| url.origin().ascii_serialization())
            .collect()
    }
}

/// Only `https` and inline images, so that the logo can't downgrade the page.
fn loadable(logo: &str) -> bool {
    match Url::parse(logo) {
        Ok(url) if url.scheme() == "https" => url.host().is_some(),
        // Images never run scripts, even SVG ones.
        Ok(url) if url.scheme() == "data" => logo.starts_with("data:image/"),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brand(name: Option<&str>, logo: Option<&str>) -> Brand {
        Brand {
            name: name.map(str::to_owned),
            logo: logo.map(str::to_owned),
            logo_dark: None,
            accent: None,
        }
    }

    #[test]
    fn nothing_set_keeps_zeroshares_own_header() {
        assert!(brand(None, None).props().is_none());
        assert!(brand(Some("  "), None).props().is_none());
    }

    #[test]
    fn logos_load_only_over_https_or_inline() {
        let https = brand(Some("Acme"), Some("https://cdn.example.com/acme.png"));
        assert_eq!(
            https.props().unwrap().logo.as_deref(),
            Some("https://cdn.example.com/acme.png")
        );
        assert_eq!(https.origins(), ["https://cdn.example.com"]);

        for unsafe_logo in [
            "http://example.com/a.png",
            "javascript:alert(1)",
            "data:text/html,hi",
            "/logo.png",
        ] {
            let props = brand(Some("Acme"), Some(unsafe_logo)).props().unwrap();
            assert_eq!(props.logo, None, "{unsafe_logo}");
        }
        assert!(
            brand(None, Some("data:image/png;base64,AAAA"))
                .props()
                .unwrap()
                .logo
                .is_some()
        );
        assert!(
            brand(None, Some("data:image/svg+xml;base64,AAAA"))
                .props()
                .unwrap()
                .logo
                .is_some()
        );
    }
}
