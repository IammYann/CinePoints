use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("seasons", |table| {
            table.id();
            table.foreign_id("drama_id").constrained().cascade_on_delete();
            table.integer("season_number");
            table.string("title").nullable();
            table.timestamp("created_at").nullable();
        })
        .await
}
