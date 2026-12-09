use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia};

use crate::http::middleware::{HandleInertiaRequests, content_security_policy};
use crate::routes;
use crate::services::ObjectStore;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_services(|app| {
            app.singleton(async |app| ObjectStore::from_config(app.config().section()).await);
        })
        .with_middleware(|middleware, _| {
            middleware.append(content_security_policy).web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
        .with_routing(|routing, _| {
            routing.web(routes::web::routes).api(routes::api::routes).health("/up");
        })
}

pub fn create() -> Application {
    configure().create()
}
