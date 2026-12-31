use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("episodes", |table| {
            table.id();
            table.foreign_id("season_id").constrained().cascade_on_delete();
            table.integer("episode_number");
            table.string("title");
            table.integer("duration_seconds").default(0);
            table.string("hls_manifest_key");
            table.string("thumbnail_url").nullable();
            table.boolean("is_premium").default(false);
            table.big_integer("unlock_cost_points").default(60);
            table.boolean("is_published").default(false);
            table.timestamp("created_at").nullable();
        })
        .await
}
