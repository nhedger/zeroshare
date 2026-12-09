use laravel::db::Transaction;

/// When the sender cleared the share from their history. It stays downloadable until it expires.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("shares", |table| {
            table.timestamp("cleared_at").nullable();
        })
        .await
}
