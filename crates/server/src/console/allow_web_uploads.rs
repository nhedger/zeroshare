use laravel::console::{Console, command};
use laravel::container::Inject;

use crate::services::ObjectStore;

/// Let the web client at APP_URL transfer files to and from the bucket, replacing its CORS rules.
#[command("bucket:cors")]
async fn allow_web_uploads(console: &mut Console, store: Inject<ObjectStore>) -> laravel::Result<()> {
    let url = laravel::config().app.url.to_string();
    let origin = url::Url::parse(&url)?.origin().ascii_serialization();
    store.allow_origin(&origin).await?;
    console.info(format!("The bucket now accepts browsers on {origin}."));

    Ok(())
}
