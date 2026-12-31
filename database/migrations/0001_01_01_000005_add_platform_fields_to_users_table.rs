use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("users", |table| {
            table.string("timezone").default("UTC");
            table.string("status").default("active");
            table.string("role").default("user");
            table.string("ab_group").default("points");
        })
        .await
}
