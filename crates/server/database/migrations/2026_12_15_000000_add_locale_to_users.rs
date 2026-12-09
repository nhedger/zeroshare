use laravel::db::Transaction;

/// The language the account last signed in with, for the emails an admin's actions send it.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("locale").length(8).nullable();
        })
        .await
}
