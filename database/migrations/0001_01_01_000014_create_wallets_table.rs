use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("wallets", |table| {
            table.id();
            table.foreign_id("user_id").unique().constrained().cascade_on_delete();
            table.big_integer("available_balance").default(0);
            table.big_integer("pending_balance").default(0);
            table.timestamp("frozen_at").nullable();
            table.timestamps();
        })
        .await
}
