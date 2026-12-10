use laravel::db::Transaction;

/// What was sent and downloaded each day, in UTC, and how much was stored, kept after the shares
/// themselves are deleted, for the admin overview. Counting starts when this table is created.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("share_stats", |table| {
            table.string("day").length(10).primary();
            table.big_integer("shares").default(0);
            table.big_integer("bytes").default(0);
            table.big_integer("by_accounts").default(0);
            table.big_integer("to_dropboxes").default(0);
            table.big_integer("downloads").default(0);
            table.big_integer("downloaded_bytes").default(0);
            table.big_integer("stored_bytes").nullable();
        })
        .await
}
