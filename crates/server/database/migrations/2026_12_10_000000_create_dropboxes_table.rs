use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dropboxes", |table| {
            table.id();
            table.string("public_key").length(43);
            table.string("upload_hash").length(43);
            table.string("owner_hash").length(43);
            table.string("email").length(254).nullable();
            table.timestamp("notified_at").nullable();
            table.timestamp("expires_at").index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("shares", |table| {
            table.foreign_id("dropbox_id").nullable().references("dropboxes");
            table.string("sealed_secret").length(88).nullable();
            table.index(["dropbox_id", "status"]);
        })
        .await
}
