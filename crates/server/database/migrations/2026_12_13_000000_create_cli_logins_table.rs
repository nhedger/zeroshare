use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("cli_logins", |table| {
            table.id();
            table.string("code").length(9).unique();
            table.string("token_hash").length(43).unique();
            table.string("name").length(100);
            table.timestamp("expires_at").index();
            table.timestamps();
        })
        .await
}
