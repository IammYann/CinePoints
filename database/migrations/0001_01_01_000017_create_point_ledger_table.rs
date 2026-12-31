use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("point_ledger", |table| {
            table.id();
            table.foreign_id("wallet_id").constrained().cascade_on_delete();
            table.string("entry_type");
            table.big_integer("amount");
            table.big_integer("balance_before");
            table.big_integer("balance_after");
            table.string("event_id").unique();
            table.string("reason");
            table.big_integer("rule_id").nullable();
            table.big_integer("batch_id").nullable();
            table.big_integer("related_ledger_id").nullable();
            table.timestamp("created_at").nullable();
            table.index(&["wallet_id", "created_at"]);
        })
        .await
}
