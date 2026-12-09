use laravel::db::Transaction;

/// A title the owner may give a dropbox, to find it in their account. Like a share's, it isn't encrypted.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("dropboxes", |table| {
            table.string("title").length(100).nullable();
        })
        .await
}
