use laravel::db::Transaction;

/// Counts downloads in bytes, so that a file can be downloaded on its own for a part of one.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("shares", |table| {
            table.big_integer("downloaded_bytes").default(0);
            table.big_integer("bytes_left").nullable();
        })
        .await?;
    tx.query(
        "UPDATE shares SET downloaded_bytes = downloads * size, \
         bytes_left = CASE WHEN max_downloads IS NULL THEN NULL \
         ELSE GREATEST(max_downloads - downloads, 0) * size END",
    )
    .statement()
    .await?;
    tx.schema()
        .alter("shares", |table| {
            table.drop_column("downloads");
        })
        .await?;

    // What each visit to a share has been given, which it may download again without counting.
    tx.schema()
        .create("share_grants", |table| {
            table.id();
            table.foreign_id("share_id").constrained().cascade_on_delete();
            table.string("visit").length(64);
            table.big_integer("start");
            table.big_integer("end");
            table.timestamps();
            table.index(["share_id", "visit"]);
        })
        .await
}
