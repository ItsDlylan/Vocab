use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("users", |table| {
            table.id();
            table.string("name");
            table.string("email").unique();
            table.timestamp("email_verified_at").nullable();
            table.string("password");
            table.remember_token();
            // Text, because both are stored encrypted.
            table.text("grok_webhook_url").nullable();
            table.text("grok_webhook_key").nullable();
            table.big_integer("points").default(0);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("api_keys", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name");
            table.string("ability").length(20); // grok or menubar
            table.string("hash").length(64).unique();
            table.timestamp("last_used_at").nullable();
            table.timestamps();
        })
        .await
}
