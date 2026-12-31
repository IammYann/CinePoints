use laravel::db::{self, Transaction, col, values};

pub async fn migrate(_tx: &mut Transaction<'_>) -> laravel::Result<()> {
    let rules = [
        ("daily_checkin", "Daily Check-in (Days 1-7)", r#"{"days":[5,7,9,12,14,17,20]}"#),
        ("rewarded_ad", "Rewarded Ad", r#"{"points":10,"max_per_day":5}"#),
        ("episode_complete", "Episode Completion (Series)", r#"{"points":3,"max_per_day":10,"min_percent":80}"#),
        ("season_complete", "Full Season / Movie Bonus", r#"{"points":50,"max_per_day":1}"#),
        ("referral_bonus", "Referral Bonus", r#"{"points":70,"max_per_month":5}"#),
        ("daily_cap", "Daily Earning Cap", r#"{"max_points_per_day":100}"#),
    ];

    for (code, name, config_json) in rules {
        let exists = db::table("reward_rules")
            .filter(col("code").eq(code))
            .select(["id"])
            .first::<i64>()
            .await?
            .is_some();

        if !exists {
            db::table("reward_rules")
                .insert(values! {
                    "code": code,
                    "name": name,
                    "config_json": config_json,
                    "is_active": true,
                    "updated_at": laravel::time::Timestamp::now(),
                })
                .await?;
        }
    }

    Ok(())
}
