use std::fmt;
use std::str::FromStr;

use anyhow::{Context, Result, bail};
use reqwest::Url;
use zeroshare_crypto::{DropboxAddress, DropboxSecret, ShareSecret};
use zeroshare_protocol::Token;

const OWNER_PREFIX: &str = "delete.";

/// The path after a dropbox's ID that marks its owner's link.
const FILES_SUFFIX: &str = "/files";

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

/// A link that lets its holder send files to a dropbox.
#[derive(Debug)]
pub struct DropboxLink {
    pub server: Url,
    pub id: String,
    pub address: DropboxAddress,
}

/// A link that lets a dropbox's owner open and delete what it received.
#[derive(Debug)]
pub struct DropboxOwnerLink {
    pub server: Url,
    pub id: String,
    pub secret: DropboxSecret,
}

impl fmt::Display for DropboxLink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}d/{}#{}", self.server, self.id, self.address.to_fragment())
    }
}

impl fmt::Display for DropboxOwnerLink {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}d/{}{FILES_SUFFIX}#{}",
            self.server,
            self.id,
            self.secret.to_fragment()
        )
    }
}

impl FromStr for DropboxLink {
    type Err = anyhow::Error;

    fn from_str(link: &str) -> Result<Self> {
        let (server, id, fragment) = split(link, "/d/")?;
        if id.ends_with(FILES_SUFFIX) {
            bail!("this is the dropbox owner's link; give senders the other one, without /files");
        }

        Ok(Self {
            server,
            id,
            address: fragment.parse()?,
        })
    }
}

impl FromStr for DropboxOwnerLink {
    type Err = anyhow::Error;

    fn from_str(link: &str) -> Result<Self> {
        let (server, id, fragment) = split(link, "/d/")?;
        let id = id
            .strip_suffix(FILES_SUFFIX)
            .context("this is a dropbox's upload link; open it with the owner's link, which ends in /files")?;

        Ok(Self {
            server,
            id: id.to_owned(),
            secret: fragment.parse()?,
        })
    }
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
        let (server, id, fragment) = split(link, "/s/")?;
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
        let (server, id, fragment) = split(link, "/s/")?;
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

/// Splits a link into its server, the ID after `marker` with anything that follows it, and its fragment.
fn split(link: &str, marker: &str) -> Result<(Url, String, String)> {
    let mut server = Url::parse(link).context("this isn't a zeroshare link")?;
    let fragment = server
        .fragment()
        .context("the link is missing the key after its `#`; quote it and copy all of it")?
        .to_owned();
    let (base, id) = server
        .path()
        .rsplit_once(marker)
        .map(|(base, id)| (format!("{base}/"), id.to_owned()))
        .context("this isn't a zeroshare link")?;
    let bare_id = id.strip_suffix(FILES_SUFFIX).unwrap_or(&id);
    if bare_id.is_empty() || !bare_id.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        bail!("the link's ID is malformed");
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

    #[test]
    fn dropbox_links_round_trip_and_are_not_interchangeable() {
        let secret = DropboxSecret::generate(Protection::Link).unwrap();
        let address = secret.derive_keys(None).unwrap().public_key().address();
        let owner = DropboxOwnerLink {
            server: "https://example.com/".parse().unwrap(),
            id: "Xk9b2a".into(),
            secret,
        };
        let upload = DropboxLink {
            server: owner.server.clone(),
            id: owner.id.clone(),
            address,
        };

        let parsed: DropboxOwnerLink = owner.to_string().parse().unwrap();
        assert_eq!((&parsed.server, parsed.id.as_str()), (&owner.server, "Xk9b2a"));
        assert_eq!(parsed.to_string(), owner.to_string());
        let parsed: DropboxLink = upload.to_string().parse().unwrap();
        assert_eq!(parsed.address, address);
        assert!(owner.to_string().parse::<DropboxLink>().is_err());
        assert!(upload.to_string().parse::<DropboxOwnerLink>().is_err());
        assert!(upload.to_string().parse::<ShareLink>().is_err());
    }
}
