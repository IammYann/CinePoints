use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("watch_progress", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.foreign_id("episode_id").constrained().cascade_on_delete();
            table.integer("position_seconds").default(0);
            table.integer("played_seconds").default(0);
            table.decimal("percent_played", 5, 2).default(0.0);
            table.boolean("completed").default(false);
            table.timestamp("completed_at").nullable();
            table.timestamp("updated_at").nullable();
            table.unique(&["user_id", "episode_id"]);
        })
        .await
}
