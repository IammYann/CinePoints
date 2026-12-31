use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fraud_signals", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("signal_type");
            table.string("fingerprint_hash").nullable();
            table.string("rule_code").nullable();
            table.json("payload_json").nullable();
            table.string("status").default("pending_review");
            table.big_integer("held_points").default(0);
            table.big_integer("reviewed_by").nullable();
            table.timestamp("reviewed_at").nullable();
            table.timestamp("created_at").nullable();
            table.index(&["status", "created_at"]);
        })
        .await
}
