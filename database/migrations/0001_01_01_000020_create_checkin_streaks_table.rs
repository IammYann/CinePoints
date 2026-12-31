use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("checkin_streaks", |table| {
            table.id();
            table.foreign_id("user_id").unique().constrained().cascade_on_delete();
            table.integer("current_streak").default(0);
            table.date("last_checkin_date").nullable();
            table.big_integer("restored_by_admin_id").nullable();
            table.timestamp("updated_at").nullable();
        })
        .await
}
