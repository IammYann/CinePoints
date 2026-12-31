use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ad_views", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("provider");
            table.string("external_ad_id").unique().nullable();
            table.string("status").default("started");
            table.timestamp("started_at");
            table.timestamp("confirmed_at").nullable();
            table.timestamp("expires_at");
        })
        .await
}
