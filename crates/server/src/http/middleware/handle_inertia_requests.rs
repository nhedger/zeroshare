use laravel::inertia::{self, Props, props};
use laravel::prelude::*;
use serde_json::json;

use super::localized_page;
use crate::config::{Accounts, Brand};
use crate::http::handlers::admin;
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
        let on_admin_page = user.as_ref().is_some_and(|user| user.is_admin)
            && localized_page(request.path()).is_some_and(|page| page == "/admin" || page.starts_with("/admin/"));
        let attention = match on_admin_page {
            true => Some(admin::attention().await?),
            false => None,
        };

        Ok(props! {
            accounts => accounts.enabled(&config),
            // Whether the header links to the history page.
            history => user.is_some(),
            brand => config.section::<Brand>().props(),
            locale => Locale::current().code(),
            // The page without its language, to switch to it in another; none where the address is the same in each.
            localizedPath => localized_page(request.path()),
            // For the inline styles and scripts Flux adds, such as its toasts.
            cspNonce => laravel::view::csp_nonce(),
            // What waits for an admin, on the admin pages.
            attention,
            user => user.map(|user| json!({ "name": user.name, "email": user.email, "avatar": user.avatar_url(), "isAdmin": user.is_admin })),
        })
    }
}
