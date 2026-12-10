use laravel::db::Transaction;

/// Counts whole downloads again, now that files can't be downloaded on their own. A share counts
/// one download for any part of one that was downloaded, so a limit never allows more than before.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema().drop("share_grants").await?;
    tx.schema()
        .alter("shares", |table| {
            table.big_integer("downloads").default(0);
        })
        .await?;
    tx.query("UPDATE shares SET downloads = CEIL(downloaded_bytes * 1.0 / GREATEST(size, 1))")
        .statement()
        .await?;
    tx.schema()
        .alter("shares", |table| {
            table.drop_column("downloaded_bytes");
            table.drop_column("bytes_left");
        })
        .await
}
