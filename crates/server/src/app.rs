use laravel::foundation::ApplicationBuilder;
use laravel::http::middleware::TokenMismatch;
use laravel::prelude::*;
use laravel::{Application, inertia, model};

use crate::config::{Accounts, Brand, GITLAB, INFOMANIAK, Legal, OIDC_IDS, Proxies, oidc_providers};
use crate::content::LegalDocuments;
use crate::http::middleware::{HandleInertiaRequests, content_security_policy, set_locale};
use crate::http::toast;
use crate::locale;
use crate::models::User;
use crate::oidc::OpenIdConnect;
use crate::routes;
use crate::services::ObjectStore;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_services(|app| {
            app.singleton(async |app| ObjectStore::from_config(app.config().section()).await);
            app.singleton(async |app| LegalDocuments::load(app.config().section::<Legal>()).await);
            for id in OIDC_IDS {
                app.social().extend(id, move |config| {
                    let provider = oidc_providers(config).into_iter().find(|provider| provider.id == id);
                    provider.map_or_else(OpenIdConnect::unconfigured, |provider| OpenIdConnect {
                        authorize_url: provider.authorize_url,
                        token_url: provider.token_url,
                        userinfo_url: provider.userinfo_url,
                    })
                });
            }
            app.social().extend(INFOMANIAK, |_| OpenIdConnect::infomaniak());
            app.social().extend(GITLAB, |config| {
                OpenIdConnect::gitlab(&config.section::<Accounts>().gitlab_url)
            });
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_views(|views, config| {
            // Generated from a parsed color, so it holds nothing but color values.
            let accent = config.section::<Brand>().accent.map(|accent| accent.css());
            views.share("accent_css", accent);
        })
        .with_middleware(|middleware, config| {
            let proxies = config.section::<Proxies>().list();
            if !proxies.is_empty() {
                // Shares would keep the proxy's address instead of the sender's...
                if let Err(error) = middleware.try_trust_proxies(proxies) {
                    panic!("ZEROSHARE_TRUSTED_PROXIES is invalid: {error}");
                }
            }
            middleware.append(content_security_policy).web(|web| {
                web.append(set_locale)
                    .append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_errors(|errors, _| {
            // A form left open past its session would otherwise show a bare error page...
            errors.render(|_: &TokenMismatch, request, _| {
                request.header("X-Inertia").is_some().then(|| {
                    let _ = toast::error(locale::text().page_expired);
                    Redirect::back().status(303)
                })
            });
        })
        .booted(async |app| {
            // An operator's legal documents are read once, and a missing one stops the server.
            app.resolve::<LegalDocuments>().await?;

            Ok(())
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
