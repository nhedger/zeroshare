use laravel::Application;
use laravel::foundation::ApplicationBuilder;

/// Create a fresh application for tests, reading `.env.testing` or `.env` with the overrides below.
pub fn create() -> Application {
    configure().create()
}

pub fn configure() -> ApplicationBuilder {
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "true"),
            ("BCRYPT_ROUNDS", "4"),
            ("BROADCAST_CONNECTION", "discard"),
            ("CACHE_STORE", "memory"),
            ("FEATURE_STORE", "memory"),
            ("INERTIA_SSR", "false"),
            ("MAIL_MAILER", "log"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
            ("SEARCH_ENGINE", "database"),
            ("SESSION_DRIVER", "memory"),
            ("SMS_SENDER", "log"),
            ("WORKFLOW_STORE", "memory"),
            ("ZEROSHARE_UPLOAD_TOKEN", ""),
            ("ZEROSHARE_BRAND_NAME", ""),
            ("ZEROSHARE_BRAND_LOGO", ""),
            ("ZEROSHARE_BRAND_LOGO_DARK", ""),
            ("ZEROSHARE_ACCENT", ""),
            ("ZEROSHARE_PRIVACY_FILE", ""),
            ("ZEROSHARE_TERMS_FILE", ""),
            ("ZEROSHARE_REQUIRE_ACCOUNT", "false"),
            ("ZEROSHARE_EMAIL_LINKS", "false"),
            ("ZEROSHARE_ALLOWED_EMAILS", ""),
            ("ZEROSHARE_NOTIFICATIONS_REQUIRE_ACCOUNT", "false"),
            ("GOOGLE_ENABLED", "false"),
            ("GITHUB_ENABLED", "false"),
            ("MICROSOFT_ENABLED", "false"),
            ("INFOMANIAK_ENABLED", "false"),
            ("GITLAB_ENABLED", "false"),
            ("GITLAB_CLIENT_ID", ""),
            ("GITLAB_CLIENT_SECRET", ""),
            ("GITLAB_URL", "https://gitlab.com"),
            ("INFOMANIAK_CLIENT_ID", ""),
            ("INFOMANIAK_CLIENT_SECRET", ""),
            ("GOOGLE_CLIENT_ID", ""),
            ("GOOGLE_CLIENT_SECRET", ""),
            ("GITHUB_CLIENT_ID", ""),
            ("GITHUB_CLIENT_SECRET", ""),
            ("MICROSOFT_CLIENT_ID", ""),
            ("MICROSOFT_CLIENT_SECRET", ""),
            ("OIDC_1_CLIENT_ID", ""),
            ("OIDC_1_CLIENT_SECRET", ""),
            ("OIDC_1_AUTHORIZE_URL", ""),
            ("OIDC_2_CLIENT_ID", ""),
            ("OIDC_2_CLIENT_SECRET", ""),
            ("OIDC_2_AUTHORIZE_URL", ""),
        ])
        .refresh_database()
}
