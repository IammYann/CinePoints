use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("referral_invites", |table| {
            table.id();
            table.big_integer("referrer_id").unsigned();
            table.string("token").unique();
            table.big_integer("used_by_user_id").unsigned().nullable();
            table.timestamp("used_at").nullable();
            table.timestamp("created_at").nullable();
            table.foreign("referrer_id").references("users", ["id"]).cascade_on_delete();
        })
        .await
}
