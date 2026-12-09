use laravel::http::{Next, middleware};
use laravel::prelude::*;
use laravel::view;

use crate::config::Brand;
use crate::models::{GRAVATAR, PICTURE_ORIGINS};
use crate::services::ObjectStore;

/// Confines the web client, which handles keys and plaintext, to this server and the bucket.
///
/// It covers scripts as well as pages, because a worker follows the policy of its own script.
#[middleware]
pub async fn content_security_policy(request: Request, next: Next) -> laravel::Result<Response> {
    // Vite's development server runs on another origin and injects inline code...
    let app = &laravel::config().app;
    if app.debug && app.public_path("hot").exists() {
        return Ok(next.run(request).await);
    }

    let nonce = laravel::str::random(32);
    view::use_csp_nonce(&nonce);
    let store = laravel::resolve::<ObjectStore>().await?;
    // Downloads start in a frame. Flux draws some of its icons as `data:` images...
    let config = laravel::config();
    let mut images: Vec<String> = PICTURE_ORIGINS.iter().map(|origin| (*origin).to_owned()).collect();
    images.extend(config.section::<Brand>().origins());
    let pictures = images.join(" ");
    let policy = format!(
        "default-src 'none'; script-src 'self' 'nonce-{nonce}' 'wasm-unsafe-eval'; style-src 'self' 'nonce-{nonce}'; font-src 'self'; \
         img-src 'self' data: {GRAVATAR} {pictures}; connect-src 'self' {}; worker-src 'self'; frame-src 'self'; \
         base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
        store.origin()
    );

    Ok(next.run(request).await.with_header("content-security-policy", policy))
}
