use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("episode_unlocks", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("episode_id").constrained().cascade_on_delete();
            table.foreign_id("redemption_id").constrained().cascade_on_delete();
            table.timestamp("created_at").nullable();
            table.unique(&["user_id", "episode_id"]);
        })
        .await
}
