use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.id();
            table.big_integer("actor_id");
            table.string("action");
            table.string("target_type");
            table.big_integer("target_id");
            table.json("before_json").nullable();
            table.json("after_json").nullable();
            table.timestamp("created_at").nullable();
            table.index(&["target_type", "target_id"]);
        })
        .await
}
