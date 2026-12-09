use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name").nullable();
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            // Always empty: people sign in with emailed links or a provider. The auth guard expects the column.
            table.string("password").nullable();
            table.remember_token();
            table.string("provider").length(64).nullable();
            table.string("provider_id").nullable();
            table.text("picture").nullable();
            table.timestamps();

            table.unique(["provider", "provider_id"]);
        })
        .await?;

    tx.schema()
        .create("sign_in_links", |table| {
            table.id();
            table.string("email").length(254).index();
            table.string("token_hash").length(43).unique();
            table.string("code_hash").length(64);
            table.small_integer("attempts").default(0);
            table.timestamp("expires_at").index();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("api_tokens", |table| {
            table.id();
            table.foreign_id("user_id").index().references("users");
            table.string("name").length(100);
            table.string("token_hash").length(43).unique();
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await?;

    for owned in ["shares", "dropboxes"] {
        tx.schema()
            .alter(owned, |table| {
                table.foreign_id("user_id").nullable().index().references("users");
            })
            .await?;
    }

    Ok(())
}
