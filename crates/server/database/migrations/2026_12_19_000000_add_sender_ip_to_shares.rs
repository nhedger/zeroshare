use laravel::db::Transaction;

/// The address the share was uploaded from, for admins handling abuse. It goes with the share.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("shares", |table| {
            table.string("sender_ip").length(45).nullable();
        })
        .await
}
