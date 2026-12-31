use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("watchlist", |table| {
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("drama_id").constrained().cascade_on_delete();
            table.timestamp("created_at").nullable();
            table.primary(&["user_id", "drama_id"]);
        })
        .await
}
