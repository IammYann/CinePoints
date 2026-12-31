use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("dramas", |table| {
            table.boolean("is_premium").default(false);
            table.big_integer("unlock_cost_points").default(60);
        })
        .await
}
