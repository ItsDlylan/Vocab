use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("terms", |table| {
            table.string("image").length(60).nullable(); // A file in storage, under images/.
        })
        .await
}
