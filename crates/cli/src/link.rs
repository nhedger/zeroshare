use std::fmt;
use std::str::FromStr;

use anyhow::{Context, Result, bail};
use reqwest::Url;
use zeroshare_crypto::ShareSecret;
use zeroshare_protocol::Token;

const OWNER_PREFIX: &str = "delete.";

/// A link that lets its holder download and decrypt a share.
#[derive(Debug)]
pub struct ShareLink {
    pub server: Url,
    pub id: String,
    pub secret: ShareSecret,
}

/// A link that lets its holder delete a share, but not read it.
#[derive(Debug)]
pub struct DeleteLink {
    pub server: Url,
    pub id: String,
    pub owner: Token,
}

impl fmt::Display for ShareLink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}s/{}#{}", self.server, self.id, self.secret.to_fragment())
    }
}

impl fmt::Display for DeleteLink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}s/{}#{OWNER_PREFIX}{}", self.server, self.id, self.owner.expose())
    }
}

impl FromStr for ShareLink {
    type Err = anyhow::Error;

    fn from_str(link: &str) -> Result<Self> {
        let (server, id, fragment) = split(link)?;
        if fragment.starts_with(OWNER_PREFIX) {
            bail!("this link only deletes the share; ask the sender for the share link");
        }

        Ok(Self {
            server,
            id,
            secret: fragment.parse()?,
        })
    }
}

impl FromStr for DeleteLink {
    type Err = anyhow::Error;

    fn from_str(link: &str) -> Result<Self> {
        let (server, id, fragment) = split(link)?;
        let owner = fragment
            .strip_prefix(OWNER_PREFIX)
            .context("this isn't a delete link; `send` printed one next to the share link")?;

        Ok(Self {
            server,
            id,
            owner: owner.parse()?,
        })
    }
}

/// Splits a link into its server, share ID, and fragment.
fn split(link: &str) -> Result<(Url, String, String)> {
    let mut server = Url::parse(link).context("this isn't a zeroshare link")?;
    let fragment = server
        .fragment()
        .context("the link is missing the key after its `#`; quote it and copy all of it")?
        .to_owned();
    let (base, id) = server
        .path()
        .rsplit_once("/s/")
        .map(|(base, id)| (format!("{base}/"), id.to_owned()))
        .context("this isn't a zeroshare link")?;
    if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        bail!("the link's share ID is malformed");
    }
    server.set_path(&base);
    server.set_query(None);
    server.set_fragment(None);

    Ok((server, id, fragment))
}

#[cfg(test)]
mod tests {
    use zeroshare_crypto::Protection;

    use super::*;

    #[test]
    fn links_round_trip_and_are_not_interchangeable() {
        let share = ShareLink {
            server: "https://example.com/files/".parse().unwrap(),
            id: "0a1b".into(),
            secret: ShareSecret::generate(Protection::LinkAndPassphrase).unwrap(),
        };
        let delete = DeleteLink {
            server: share.server.clone(),
            id: share.id.clone(),
            owner: Token::generate().unwrap(),
        };

        let parsed: ShareLink = share.to_string().parse().unwrap();
        assert_eq!((&parsed.server, &parsed.id), (&share.server, &share.id));
        assert_eq!(parsed.to_string(), share.to_string());
        assert_eq!(
            delete.to_string().parse::<DeleteLink>().unwrap().to_string(),
            delete.to_string()
        );
        assert!(share.to_string().parse::<DeleteLink>().is_err());
        assert!(delete.to_string().parse::<ShareLink>().is_err());
    }
}
