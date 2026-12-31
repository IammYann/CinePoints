use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("drama_genre", |table| {
            table.foreign_id("drama_id").constrained().cascade_on_delete();
            table.foreign_id("genre_id").constrained().cascade_on_delete();
            table.primary(&["drama_id", "genre_id"]);
        })
        .await
}
