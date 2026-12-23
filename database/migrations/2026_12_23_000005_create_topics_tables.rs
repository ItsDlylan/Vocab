use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("topics", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("name").length(120); // What words are generated for. Terms carry the same name.
            table.string("key").length(120); // Lowercased name, to catch duplicates.
            table.text("goal").nullable();
            table.text("covers").nullable();
            table.timestamps();
            table.unique(["user_id", "key"]);
        })
        .await?;

    tx.schema()
        .create("topic_drafts", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("idea").length(500);
            table.json("options").nullable(); // Null until Grok answers.
            table.timestamps();
        })
        .await
}
