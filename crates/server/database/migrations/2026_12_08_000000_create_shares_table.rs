use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("shares", |table| {
            table.string("id").length(32).primary();
            table.string("status").length(16);
            table.text("manifest");
            table.big_integer("size");
            table.text("upload_id");
            table.string("access_hash").length(43);
            table.string("owner_hash").length(43);
            table.big_integer("max_downloads").nullable();
            table.big_integer("downloads").default(0);
            table.timestamp("expires_at").index();
            table.timestamps();

            table.index(["status", "created_at"]);
        })
        .await
}
