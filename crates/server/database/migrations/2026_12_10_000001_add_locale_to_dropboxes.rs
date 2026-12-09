use laravel::db::Transaction;

/// The language a dropbox was created in, for its owner's emails.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("dropboxes", |table| {
            table.string("locale").length(5).default("en");
        })
        .await
}
