use laravel::db::Transaction;

/// Senders may ask to hear when their share is downloaded. Addresses that aren't the sender's own
/// account's must be confirmed before they get anything, and so must dropboxes' from now on.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("shares", |table| {
            table.string("email").length(254).nullable();
            table.timestamp("email_confirmed_at").nullable();
            table.string("locale").length(5).default("en");
            table.timestamp("notified_at").nullable();
        })
        .await?;
    tx.schema()
        .alter("dropboxes", |table| {
            table.timestamp("email_confirmed_at").nullable();
        })
        .await?;

    // Dropboxes from before confirmation keep getting the notes their owners asked for.
    tx.query("UPDATE dropboxes SET email_confirmed_at = created_at WHERE email IS NOT NULL")
        .statement()
        .await?;

    Ok(())
}
