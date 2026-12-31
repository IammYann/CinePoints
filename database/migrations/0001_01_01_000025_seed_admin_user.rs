use laravel::db::{self, Transaction, col, values};

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let exists = db::table("users")
        .filter(col("email").eq("admin@example.com"))
        .select(["id"])
        .first::<i64>()
        .await?
        .is_some();

    if !exists {
        let admin_password = std::env::var("ADMIN_DEFAULT_PASSWORD")
            .unwrap_or_else(|_| "change-me-admin-password".to_string());
        let password_hash = laravel::hash::make(&admin_password).await?;
        let uid = db::table("users")
            .insert_get_id(
                values! {
                    "name": "Admin",
                    "email": "admin@example.com",
                    "password": password_hash.as_str(),
                    "timezone": "UTC",
                    "status": "active",
                    "role": "admin",
                    "ab_group": "points",
                },
                "id",
            )
            .await? as i64;

        db::table("wallets")
            .insert(values! {
                "user_id": uid,
                "available_balance": 0_i64,
                "pending_balance": 0_i64,
            })
            .await?;
    }

    Ok(())
}
