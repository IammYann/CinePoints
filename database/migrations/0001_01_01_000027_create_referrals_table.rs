use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("referrals", |table| {
            table.id();
            table.big_integer("referrer_id").unsigned();
            table.big_integer("referred_user_id").unsigned().unique();
            table.foreign("referrer_id").references("users", ["id"]).cascade_on_delete();
            table.foreign("referred_user_id").references("users", ["id"]).cascade_on_delete();
            table.big_integer("points_awarded").default(70);
            table.timestamp("created_at").nullable();
            table.index(&["referrer_id", "created_at"]);
        })
        .await
}
