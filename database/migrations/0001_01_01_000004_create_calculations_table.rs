use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("calculations", |table| {
            table.id();
            table.string("operation");
            table.double("left_operand");
            table.double("right_operand");
            table.double("result");
            table.timestamps();
        })
        .await
}
