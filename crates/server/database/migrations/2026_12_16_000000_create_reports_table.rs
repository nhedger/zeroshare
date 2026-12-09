use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    // A report carries the share's full link, key included, so that admins can see what's
    // reported. Its link, passphrase and what the reporter wrote are cleared once it's resolved.
    tx.schema()
        .create("reports", |table| {
            table.id();
            table.big_integer("share_id").unsigned().index();
            table.string("category").length(32);
            table.text("link").nullable();
            table.text("passphrase").nullable();
            table.text("description").nullable();
            table.string("reporter_email").nullable();
            // Copyright reports come from the rights holder or their representative.
            table.string("claimant_role").length(16).nullable();
            table.string("rights_holder").nullable();
            table.text("work").nullable();
            // Who sent the share when it was reported, which outlives the share and the account.
            table.string("sender_email").nullable();
            table.timestamp("resolved_at").nullable().index();
            table.timestamps();
        })
        .await?;

    // A held share can't be downloaded, and isn't deleted, until an admin releases or deletes it.
    tx.schema()
        .alter("shares", |table| {
            table.timestamp("held_at").nullable();
        })
        .await
}
