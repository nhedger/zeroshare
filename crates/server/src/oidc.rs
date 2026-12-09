//! Sign-in through OpenID Connect: Infomaniak, GitLab, or any other provider, such as Okta or Keycloak.

use laravel::auth::social::{self, Driver, Profile, Tokens};

pub struct OpenIdConnect {
    pub authorize_url: String,
    pub token_url: String,
    pub userinfo_url: String,
}

impl OpenIdConnect {
    /// A numbered provider whose URLs aren't set. The login page never offers it, so it's never used.
    pub fn unconfigured() -> Self {
        Self {
            authorize_url: String::new(),
            token_url: String::new(),
            userinfo_url: String::new(),
        }
    }

    pub fn infomaniak() -> Self {
        Self {
            authorize_url: "https://login.infomaniak.com/authorize".to_owned(),
            token_url: "https://login.infomaniak.com/token".to_owned(),
            userinfo_url: "https://login.infomaniak.com/oauth2/userinfo".to_owned(),
        }
    }

    /// GitLab.com, or a self-hosted GitLab at `server`, such as `https://gitlab.example.com`.
    pub fn gitlab(server: &str) -> Self {
        let server = server.trim_end_matches('/');
        Self {
            authorize_url: format!("{server}/oauth/authorize"),
            token_url: format!("{server}/oauth/token"),
            userinfo_url: format!("{server}/oauth/userinfo"),
        }
    }
}

impl Driver for OpenIdConnect {
    fn authorize_url(&self) -> String {
        self.authorize_url.clone()
    }

    fn token_url(&self) -> String {
        self.token_url.clone()
    }

    fn scopes(&self) -> &[&str] {
        &["openid", "profile", "email"]
    }

    async fn user(&self, tokens: &Tokens<'_>) -> Result<Profile, social::Error> {
        tokens.user_info(&self.userinfo_url).await
    }
}
