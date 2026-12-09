use laravel::db::Transaction;

/// A title the sender may give a share, to find it in their history. Unlike everything else, it isn't encrypted.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("shares", |table| {
            table.string("title").length(100).nullable();
        })
        .await
}
