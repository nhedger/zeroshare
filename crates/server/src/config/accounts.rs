use laravel::config::{Config, Section};
use serde::Serialize;

use super::claims::{self, RequiredClaim};
use super::oidc::{offered_oidc_providers, oidc_providers};

/// Who may have an account, how they sign in, and whether sending needs one.
///
/// Each sign-in provider is offered once it's switched on, such as with `GITHUB_ENABLED`, and its
/// `*_CLIENT_ID` and `*_CLIENT_SECRET` are set. Other OpenID Connect providers are numbered, in
/// `super::oidc`.
#[derive(Debug, Clone, Section)]
pub struct Accounts {
    /// Whether sending files and creating dropboxes needs an account (or the upload token).
    /// Downloading, and sending to a dropbox, never do.
    #[env("ZEROSHARE_REQUIRE_ACCOUNT", default = false)]
    pub required: bool,

    /// Whether only accounts (and the upload token) may ask for emails about their shares and
    /// dropboxes. Otherwise guests may too, once they confirm their address.
    #[env("ZEROSHARE_NOTIFICATIONS_REQUIRE_ACCOUNT", default = false)]
    pub notifications_need_account: bool,

    /// Where people can write to the operator, which emails about suspended or deleted accounts give.
    #[env("ZEROSHARE_CONTACT_EMAIL")]
    pub contact_email: Option<String>,

    /// Whether people may sign in with a link or code sent to their email address. The first
    /// sign-in creates their account.
    #[env("ZEROSHARE_EMAIL_LINKS", default = false)]
    pub email_links: bool,

    /// Whether people may sign in with Google, once `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET` are set.
    #[env("GOOGLE_ENABLED", default = false)]
    pub google: bool,

    /// Whether people may sign in with GitHub, once `GITHUB_CLIENT_ID` and `GITHUB_CLIENT_SECRET` are set.
    #[env("GITHUB_ENABLED", default = false)]
    pub github: bool,

    /// Whether people may sign in with Microsoft, once `MICROSOFT_CLIENT_ID` and `MICROSOFT_CLIENT_SECRET` are set.
    #[env("MICROSOFT_ENABLED", default = false)]
    pub microsoft: bool,

    /// Whether people may sign in with GitLab, once `GITLAB_CLIENT_ID` and `GITLAB_CLIENT_SECRET` are set.
    #[env("GITLAB_ENABLED", default = false)]
    pub gitlab: bool,

    /// The GitLab that people sign in with: GitLab.com, or your own.
    #[env("GITLAB_URL", default = "https://gitlab.com")]
    pub gitlab_url: String,

    /// Scopes to ask GitLab for besides `openid profile email`.
    #[env("GITLAB_SCOPES")]
    pub gitlab_scopes: Option<String>,

    /// What a GitLab profile must have to sign in, such as `groups=acme/file-sharing`.
    #[env("GITLAB_REQUIRED_CLAIM")]
    pub gitlab_required_claim: Option<RequiredClaim>,

    /// Whether people may sign in with Infomaniak, once `INFOMANIAK_CLIENT_ID` and `INFOMANIAK_CLIENT_SECRET` are set.
    #[env("INFOMANIAK_ENABLED", default = false)]
    pub infomaniak: bool,

    /// The email addresses and domains that may have an account, separated by commas, such as
    /// `example.com, *.example.com, someone@example.org`, where `*.` matches any subdomain but not
    /// the domain itself. Anyone may when it's empty.
    #[env("ZEROSHARE_ALLOWED_EMAILS", default = "")]
    pub allowed_emails: String,
}

/// A sign-in provider that the login page offers.
#[derive(Debug, Clone, Serialize)]
pub struct SignInProvider {
    pub id: &'static str,
    pub name: String,
    /// The button's own icon, as a `data:image/` URL, for providers the web client has none for.
    pub icon: Option<String>,
}

/// GitLab, which signs in through OpenID Connect, on GitLab.com or a self-hosted server.
pub const GITLAB: &str = "gitlab";

/// Infomaniak, which signs in through OpenID Connect at fixed URLs.
pub const INFOMANIAK: &str = "infomaniak";

impl Accounts {
    /// Whether anyone can have an account, because at least one way to sign in is set up.
    pub fn enabled(&self, config: &Config) -> bool {
        self.email_links || !self.providers(config).is_empty()
    }

    /// The providers that are switched on and set up, in the order the login page shows them.
    pub fn providers(&self, config: &Config) -> Vec<SignInProvider> {
        let mut providers: Vec<SignInProvider> = [
            ("google", "Google", self.google),
            ("github", "GitHub", self.github),
            ("microsoft", "Microsoft", self.microsoft),
            (GITLAB, "GitLab", self.gitlab),
            (INFOMANIAK, "Infomaniak", self.infomaniak),
        ]
        .into_iter()
        .filter(|&(id, _, on)| on && config.social.client(id).is_some())
        .map(|(id, name, _)| (id, name))
        .map(|(id, name)| SignInProvider {
            id,
            name: name.to_owned(),
            icon: None,
        })
        .collect();
        providers.extend(
            offered_oidc_providers(config)
                .into_iter()
                .map(|provider| SignInProvider {
                    id: provider.id,
                    name: provider.name,
                    icon: provider.icon,
                }),
        );

        providers
    }

    /// The extra scopes to ask a provider for, and the claim its users must have, if any.
    pub fn rules(&self, config: &Config, provider: &str) -> (Vec<String>, Option<RequiredClaim>) {
        if provider == GITLAB {
            return (
                claims::scopes(self.gitlab_scopes.as_deref()),
                self.gitlab_required_claim.clone(),
            );
        }

        oidc_providers(config)
            .into_iter()
            .find(|oidc| oidc.id == provider)
            .map(|oidc| (oidc.scopes, oidc.required_claim))
            .unwrap_or_default()
    }

    /// Whether this address may have an account.
    pub fn allows(&self, email: &str) -> bool {
        let email = email.trim().to_lowercase();
        let mut allowed = self
            .allowed_emails
            .split(',')
            .map(|entry| entry.trim().trim_start_matches('@').to_lowercase())
            .filter(|entry| !entry.is_empty())
            .peekable();
        if allowed.peek().is_none() {
            return true;
        }

        let domain = email.rsplit_once('@').map(|(_, domain)| domain);
        allowed.any(|entry| {
            if entry.contains('@') {
                return email == entry;
            }
            let Some(domain) = domain else { return false };
            match entry.strip_prefix("*.") {
                // The dot keeps `*.example.com` from matching `notexample.com`.
                Some(parent) => domain
                    .strip_suffix(parent)
                    .is_some_and(|sub| sub.ends_with('.') && sub.len() > 1),
                None => domain == entry,
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn allowing(list: &str) -> Accounts {
        Accounts {
            required: false,
            notifications_need_account: false,
            contact_email: None,
            email_links: true,
            google: false,
            github: false,
            microsoft: false,
            gitlab: false,
            gitlab_url: String::new(),
            gitlab_scopes: None,
            gitlab_required_claim: None,
            infomaniak: false,
            allowed_emails: list.to_owned(),
        }
    }

    #[test]
    fn an_empty_list_allows_everyone() {
        assert!(allowing("").allows("someone@example.com"));
        assert!(allowing(" , ").allows("someone@example.com"));
    }

    #[test]
    fn domains_and_addresses_are_matched_exactly() {
        let accounts = allowing("example.com, @example.net , Boss@Example.org");

        for email in ["a@example.com", "A@EXAMPLE.COM", "b@example.net", "boss@example.org"] {
            assert!(accounts.allows(email), "{email}");
        }
        for email in [
            "a@sub.example.com",
            "a@example.com.evil.test",
            "a@notexample.com",
            "other@example.org",
            "example.com",
        ] {
            assert!(!accounts.allows(email), "{email}");
        }
    }

    #[test]
    fn wildcards_match_any_subdomain_but_not_the_domain_itself() {
        let accounts = allowing("*.example.com");

        for email in ["a@mail.example.com", "a@eu.mail.Example.com"] {
            assert!(accounts.allows(email), "{email}");
        }
        for email in [
            "a@example.com",
            "a@notexample.com",
            "a@mail.notexample.com",
            "a@.example.com",
            "a@example.com.evil.test",
        ] {
            assert!(!accounts.allows(email), "{email}");
        }
        assert!(allowing("example.com, *.example.com").allows("a@example.com"));
    }
}
