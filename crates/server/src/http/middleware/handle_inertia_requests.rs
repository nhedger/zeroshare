use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use super::localized_page;
use crate::config::{Accounts, Brand};
use crate::locale::Locale;
use crate::models::User;

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }

    // Pages hold a pass to send as the account, so the back button mustn't restore them after signing out.
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let config = laravel::config();
        let user: Option<User> = request.user().await?;

        let accounts = config.section::<Accounts>();

        Ok(props! {
            accounts => accounts.enabled(&config),
            // Whether the header links to the history page.
            history => user.is_some() || !accounts.locks_out_guests(&config),
            brand => config.section::<Brand>().props(),
            locale => Locale::current().code(),
            // The page without its language, to switch to it in another; none where the address is the same in each.
            localizedPath => localized_page(request.path()),
            // For the inline styles and scripts Flux adds, such as its toasts.
            cspNonce => laravel::view::csp_nonce(),
            user => user.map(|user| json!({ "name": user.name, "email": user.email, "avatar": user.avatar_url(), "isAdmin": user.is_admin })),
        })
    }
}
