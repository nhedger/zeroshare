use laravel::auth::social::Provider;
use laravel::auth::{Authenticatable, RememberToken};
use laravel::hash::PasswordHash;
use laravel::mail::Address;
use laravel::model::model;
use laravel::time::Timestamp;
use sha2::{Digest, Sha256};

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: u64,
    pub name: Option<String>,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    /// Always empty: people sign in with emailed links or a provider.
    #[serde(skip)]
    pub password: Option<PasswordHash>,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub provider: Option<Provider>,
    #[serde(skip)]
    pub provider_id: Option<String>,
    /// The picture from the provider the account last signed in with.
    #[serde(skip)]
    pub picture: Option<String>,
    /// Opens the admin pages. Only the `admin:grant` command grants it.
    #[default]
    pub is_admin: bool,
    /// When an admin suspended the account, which then can't sign in or send.
    pub suspended_at: Option<Timestamp>,
    /// The language the account last signed in with, for emails about it.
    pub locale: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    /// The provider's picture when pages may load it, or else the address's Gravatar. Gravatar
    /// answers `404` for addresses without one, so pages show initials instead.
    pub fn avatar_url(&self) -> String {
        if let Some(picture) = self.picture.as_deref().filter(|picture| may_load(picture)) {
            return picture.to_owned();
        }
        let hash = Sha256::digest(self.email.trim().to_lowercase());

        format!("{GRAVATAR}/avatar/{hash:x}?s=96&d=404")
    }
}

pub const GRAVATAR: &str = "https://gravatar.com";

/// Where providers keep pictures, which the content security policy lets pages load. A picture
/// from anywhere else gives way to Gravatar.
pub const PICTURE_ORIGINS: [&str; 2] = [
    "https://avatars.githubusercontent.com",
    "https://lh3.googleusercontent.com",
];

fn may_load(picture: &str) -> bool {
    PICTURE_ORIGINS
        .iter()
        .any(|origin| picture.strip_prefix(origin).is_some_and(|rest| rest.starts_with('/')))
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        match &user.name {
            Some(name) => Address::new(&user.email).with_name(name),
            None => Address::new(&user.email),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_pictures_from_known_hosts_load() {
        assert!(may_load("https://avatars.githubusercontent.com/u/1?v=4"));
        assert!(may_load("https://lh3.googleusercontent.com/a/abc=s96-c"));
        assert!(!may_load("https://avatars.githubusercontent.com.evil.test/u/1"));
        assert!(!may_load("http://avatars.githubusercontent.com/u/1"));
        assert!(!may_load("https://example.com/me.png"));
    }
}
