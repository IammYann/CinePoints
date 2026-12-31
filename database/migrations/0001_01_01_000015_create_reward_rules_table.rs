use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reward_rules", |table| {
            table.id();
            table.string("code").unique();
            table.string("name");
            table.json("config_json");
            table.boolean("is_active").default(true);
            table.timestamp("starts_at").nullable();
            table.timestamp("ends_at").nullable();
            table.big_integer("updated_by").nullable();
            table.timestamp("updated_at").nullable();
        })
        .await
}
