use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("admin_adjustments", |table| {
            table.id();
            table.foreign_id("wallet_id").constrained().cascade_on_delete();
            table.big_integer("amount");
            table.string("reason");
            table.big_integer("requested_by");
            table.big_integer("approved_by").nullable();
            table.string("status").default("pending_approval");
            table.timestamp("created_at").nullable();
            table.timestamp("applied_at").nullable();
        })
        .await
}
