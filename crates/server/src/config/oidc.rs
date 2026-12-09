//! Numbered OpenID Connect providers, such as a company's Okta or Keycloak: `OIDC_1_*`, `OIDC_2_*`,
//! and so on. Each is offered once its client and URLs are set.

use laravel::config::{Config, Section};

use super::claims::{RequiredClaim, scopes};

/// How many numbered providers zeroshare reads.
pub const OIDC_SLOTS: usize = 5;

/// One numbered provider's settings, when they're all set.
#[derive(Debug, Clone)]
pub struct OidcProvider {
    /// The name social login registers it under, such as `oidc-1`, which reads its client from
    /// `OIDC_1_CLIENT_ID` and `OIDC_1_CLIENT_SECRET`.
    pub id: &'static str,
    pub name: String,
    /// The button's icon, when `OIDC_n_ICON` is a `data:image/` URL, such as
    /// `data:image/png;base64,iVBOR...`.
    pub icon: Option<String>,
    pub authorize_url: String,
    pub token_url: String,
    pub userinfo_url: String,
    /// Scopes to ask for besides `openid profile email`, from `OIDC_n_SCOPES`.
    pub scopes: Vec<String>,
    /// What the profile must have to sign in, from `OIDC_n_REQUIRED_CLAIM`.
    pub required_claim: Option<RequiredClaim>,
}

macro_rules! oidc_slots {
    ($($slot:ident: $id:literal, $name:literal, $icon:literal, $authorize:literal, $token:literal, $userinfo:literal, $scopes:literal, $claim:literal;)*) => {
        $(
            #[derive(Debug, Clone, Section)]
            pub struct $slot {
                /// What the sign-in button calls the provider.
                #[env($name, default = "single sign-on")]
                name: String,
                #[env($icon)]
                icon: Option<String>,
                #[env($authorize)]
                authorize_url: Option<String>,
                #[env($token)]
                token_url: Option<String>,
                #[env($userinfo)]
                userinfo_url: Option<String>,
                #[env($scopes)]
                scopes: Option<String>,
                #[env($claim)]
                required_claim: Option<RequiredClaim>,
            }

            impl $slot {
                fn provider(&self) -> Option<OidcProvider> {
                    Some(OidcProvider {
                        id: $id,
                        name: self.name.clone(),
                        icon: self.icon.clone().filter(|icon| icon.starts_with("data:image/")),
                        authorize_url: self.authorize_url.clone()?,
                        token_url: self.token_url.clone()?,
                        userinfo_url: self.userinfo_url.clone()?,
                        scopes: scopes(self.scopes.as_deref()),
                        required_claim: self.required_claim.clone(),
                    })
                }
            }
        )*

        /// The numbered providers whose URLs are set, in order. Their clients may still be missing.
        pub fn oidc_providers(config: &Config) -> Vec<OidcProvider> {
            [$(config.section::<$slot>().provider()),*].into_iter().flatten().collect()
        }

        /// Every numbered provider's name, set up or not, so each can be registered.
        pub const OIDC_IDS: [&str; OIDC_SLOTS] = [$($id),*];
    };
}

oidc_slots! {
    Oidc1: "oidc-1", "OIDC_1_NAME", "OIDC_1_ICON", "OIDC_1_AUTHORIZE_URL", "OIDC_1_TOKEN_URL", "OIDC_1_USERINFO_URL", "OIDC_1_SCOPES", "OIDC_1_REQUIRED_CLAIM";
    Oidc2: "oidc-2", "OIDC_2_NAME", "OIDC_2_ICON", "OIDC_2_AUTHORIZE_URL", "OIDC_2_TOKEN_URL", "OIDC_2_USERINFO_URL", "OIDC_2_SCOPES", "OIDC_2_REQUIRED_CLAIM";
    Oidc3: "oidc-3", "OIDC_3_NAME", "OIDC_3_ICON", "OIDC_3_AUTHORIZE_URL", "OIDC_3_TOKEN_URL", "OIDC_3_USERINFO_URL", "OIDC_3_SCOPES", "OIDC_3_REQUIRED_CLAIM";
    Oidc4: "oidc-4", "OIDC_4_NAME", "OIDC_4_ICON", "OIDC_4_AUTHORIZE_URL", "OIDC_4_TOKEN_URL", "OIDC_4_USERINFO_URL", "OIDC_4_SCOPES", "OIDC_4_REQUIRED_CLAIM";
    Oidc5: "oidc-5", "OIDC_5_NAME", "OIDC_5_ICON", "OIDC_5_AUTHORIZE_URL", "OIDC_5_TOKEN_URL", "OIDC_5_USERINFO_URL", "OIDC_5_SCOPES", "OIDC_5_REQUIRED_CLAIM";
}

/// The numbered providers that the login page offers: those with their URLs and client set.
pub fn offered_oidc_providers(config: &Config) -> Vec<OidcProvider> {
    oidc_providers(config)
        .into_iter()
        .filter(|provider| config.social.client(provider.id).is_some())
        .collect()
}
