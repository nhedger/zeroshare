use laravel::db::Transaction;

/// Admins see the admin pages; `admin:grant` makes them. Suspended accounts can't sign in or send.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.boolean("is_admin").default(false);
            table.timestamp("suspended_at").nullable();
        })
        .await
}
