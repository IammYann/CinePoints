use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("point_batches", |table| {
            table.id();
            table.foreign_id("wallet_id").constrained().cascade_on_delete();
            table.big_integer("rule_id").nullable();
            table.big_integer("initial_amount");
            table.big_integer("remaining_amount");
            table.string("source_type").default("earned");
            table.boolean("expirable").default(true);
            table.timestamp("expires_at");
            table.timestamp("warned_14d_at").nullable();
            table.timestamp("warned_3d_at").nullable();
            table.timestamp("created_at").nullable();
            table.index(&["wallet_id", "expires_at"]);
        })
        .await
}
