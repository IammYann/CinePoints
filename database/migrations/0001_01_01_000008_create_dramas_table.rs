use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dramas", |table| {
            table.id();
            table.string("title");
            table.string("slug").unique();
            table.text("description").nullable();
            table.string("thumbnail_url").nullable();
            table.boolean("is_published").default(false);
            table.timestamps();
        })
        .await
}
