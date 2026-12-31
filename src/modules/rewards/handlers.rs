use laravel::db::{self, col, values}; // Grab the tools we need from the toolbox, meaning we do this step next
use laravel::prelude::*; // Grab the tools we need from the toolbox, meaning we do this step next
use serde::{Deserialize, Serialize}; // Grab the tools we need from the toolbox, meaning we do this step next
use serde_json::json; // Grab the tools we need from the toolbox, meaning we do this step next

use crate::modules::points::models::{LedgerEntryView, WalletSummary}; // Grab the tools we need from the toolbox, meaning we do this step next
use crate::modules::points::service::{credit_points, spend_points_fifo}; // Grab the tools we need from the toolbox, meaning we do this step next
use crate::modules::rewards::ad_provider::{AdProvider, AdVerifyResult, MockAdProvider}; // Grab the tools we need from the toolbox, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `RedeemInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct RedeemInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub episode_id: i64, // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `AdCallbackInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct AdCallbackInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub external_ad_id: String, // Make this visible outside this file, meaning we do this step next
    pub signature: String,      // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(Serialize)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `CheckInResponse` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct CheckInResponse {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub streak_day: i32,    // Make this visible outside this file, meaning we do this step next
    pub points_earned: i64, // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `WalletRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
struct WalletRow {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    id: i64,                                     // Do this step, meaning we do this step next
    available_balance: i64,                      // Do this step, meaning we do this step next
    pending_balance: i64,                        // Do this step, meaning we do this step next
    frozen_at: Option<laravel::time::Timestamp>, // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `StreakRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
struct StreakRow {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    current_streak: i32,               // Do this step, meaning we do this step next
    last_checkin_date: Option<String>, // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `AdViewRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
struct AdViewRow {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    id: i64,        // Do this step, meaning we do this step next
    user_id: i64,   // Do this step, meaning we do this step next
    status: String, // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `wallet_summary`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn wallet_summary(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };

    let wallet: Option<WalletRow> = db::table("wallets") // Do this step, meaning we do this step next
        .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
        .select(["id", "available_balance", "pending_balance", "frozen_at"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let Some(w) = wallet else {
        // Save this info in a labeled sticky note, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "error": "wallet not found" }))).with_status(404)); // Stop here and send this answer back right away, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    let in_14d = laravel::time::Timestamp::now() + std::time::Duration::from_secs(14 * 86400); // Save this info in a labeled sticky note, meaning we do this step next
    let expiring_soon: i64 = db::table("point_batches") // Do this step, meaning we do this step next
        .filter(col("wallet_id").eq(w.id)) // Do this step, meaning we do this step next
        .filter(col("expirable").eq(true)) // Do this step, meaning we do this step next
        .filter(col("remaining_amount").gt(0)) // Do this step, meaning we do this step next
        .filter(col("expires_at").le(in_14d)) // Do this step, meaning we do this step next
        .sum::<i64>("remaining_amount") // Do this step, meaning we do this step next
        .await? // Wait patiently until the task finishes, meaning we do this step next
        .unwrap_or(0); // Do this step, meaning we do this step next

    let today_start = format!("{} 00:00:00", laravel::time::Timestamp::now().format("%Y-%m-%d")); // Create a variable, like saving a value in a labeled box

    let mut earned_today: i64 = db::table("point_ledger") // Create a variable, like saving a value in a labeled box
        .filter(col("wallet_id").eq(w.id)) // Filter rows, like saying only give me the ones that match
        .filter(col("entry_type").eq("earned")) // Filter rows, like saying only give me the ones that match
        .filter(col("created_at").ge(today_start.as_str())) // Filter rows, like saying only give me the ones that match
        .sum::<i64>("amount") // Execute this step, like running the next instruction in the recipe
        .await? // Wait for the async database call, like pausing until the answer comes back
        .unwrap_or(0); // Execute this step, like running the next instruction in the recipe

    let mut available_balance = w.available_balance; // Create a variable, like saving a value in a labeled box
    let mut pending_balance = w.pending_balance; // Create a variable, like saving a value in a labeled box

    let daily_cap = get_rule_json("daily_cap")
        .await
        .and_then(|v| v.get("max_points_per_day").and_then(|x| x.as_i64()))
        .unwrap_or(100);

    if pending_balance > 0 && earned_today < daily_cap && w.frozen_at.is_none() {
        let release = pending_balance.min(daily_cap - earned_today);
        if release > 0 {
            let ts = laravel::time::Timestamp::now().as_second();
            let release_event = format!("pending_release:{}:{ts}", w.id);
            let _ = db::transaction(async |_| {
                // Create a variable, like saving a value in a labeled box
                db::table("wallets") // Execute this step, like running the next instruction in the recipe
                    .filter(col("id").eq(w.id)) // Filter rows, like saying only give me the ones that match
                    .decrement("pending_balance", release) // Execute this step, like running the next instruction in the recipe
                    .await?; // Wait for the async database call, like pausing until the answer comes back
                credit_points(
                    // Execute this step, like running the next instruction in the recipe
                    w.id,           // Execute this step, like running the next instruction in the recipe
                    release,        // Execute this step, like running the next instruction in the recipe
                    &release_event, // Execute this step, like running the next instruction in the recipe
                    "Pending points released for new day", // Execute this step, like running the next instruction in the recipe
                    None, // Execute this step, like running the next instruction in the recipe
                    true, // Execute this step, like running the next instruction in the recipe
                    90,   // Execute this step, like running the next instruction in the recipe
                ) // Execute this step, like running the next instruction in the recipe
                .await // Wait for the async database call, like pausing until the answer comes back
                .map_err(|e| laravel::Error::msg(e.to_string()))?; // Execute this step, like running the next instruction in the recipe
                Ok::<(), laravel::Error>(()) // Execute this step, like running the next instruction in the recipe
            }) // Execute this step, like running the next instruction in the recipe
            .await; // Wait for the async database call, like pausing until the answer comes back

            available_balance += release; // Execute this step, like running the next instruction in the recipe
            pending_balance -= release; // Execute this step, like running the next instruction in the recipe
            earned_today += release; // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
    } // End of the code block, like closing the folder

    let current_streak: i32 = db::table("checkin_streaks") // Create a variable, like saving a value in a labeled box
        .filter(col("user_id").eq(user_id)) // Filter rows, like saying only give me the ones that match
        .select(["current_streak"]) // Select columns, like choosing which fields to read
        .first() // Execute this step, like running the next instruction in the recipe
        .await? // Wait for the async database call, like pausing until the answer comes back
        .unwrap_or(0); // Execute this step, like running the next instruction in the recipe

    let daily_cap = get_rule_json("daily_cap")
        .await
        .and_then(|v| v.get("max_points_per_day").and_then(|x| x.as_i64()))
        .unwrap_or(100);
    let ad_rule = get_rule_json("rewarded_ad").await;
    let ad_points = ad_rule
        .as_ref()
        .and_then(|v| v.get("points").and_then(|x| x.as_i64()))
        .unwrap_or(10);
    let ad_max_per_day = ad_rule
        .as_ref()
        .and_then(|v| v.get("max_per_day").and_then(|x| x.as_i64()))
        .unwrap_or(5);
    let checkin_days: Vec<i64> = get_rule_json("daily_checkin")
        .await
        .and_then(|v| {
            v.get("days")
                .and_then(|d| d.as_array().map(|arr| arr.iter().filter_map(|x| x.as_i64()).collect()))
        })
        .filter(|v: &Vec<i64>| v.len() == 7)
        .unwrap_or_else(|| vec![5, 7, 9, 12, 14, 17, 20]);
    let referral_points = get_rule_json("referral_bonus")
        .await
        .and_then(|v| v.get("points").and_then(|x| x.as_i64()))
        .unwrap_or(70);

    Ok(Response::new(laravel::http::Json(
        json!({ // Return success, like handing back the finished result
            "wallet_id": w.id, // Execute this step, like running the next instruction in the recipe
            "available_balance": available_balance, // Execute this step, like running the next instruction in the recipe
            "pending_balance": pending_balance, // Execute this step, like running the next instruction in the recipe
            "expiring_soon": expiring_soon, // Execute this step, like running the next instruction in the recipe
            "is_frozen": w.frozen_at.is_some(), // Execute this step, like running the next instruction in the recipe
            "current_streak": current_streak, // Execute this step, like running the next instruction in the recipe
            "earned_today": earned_today, // Execute this step, like running the next instruction in the recipe
            "daily_cap": daily_cap,
            "ad_points": ad_points,
            "ad_max_per_day": ad_max_per_day,
            "checkin_days": checkin_days,
            "referral_points": referral_points,
        }),
    ))) // Execute this step, like running the next instruction in the recipe
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `wallet_history`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn wallet_history(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };

    let wallet_id: Option<i64> = db::table("wallets") // Do this step, meaning we do this step next
        .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
        .select(["id"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let Some(wallet_id) = wallet_id else {
        // Save this info in a labeled sticky note, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "error": "wallet not found" }))).with_status(404)); // Stop here and send this answer back right away, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    #[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `Row` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct Row {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        id: i64,             // Do this step, meaning we do this step next
        entry_type: String,  // Do this step, meaning we do this step next
        amount: i64,         // Do this step, meaning we do this step next
        balance_before: i64, // Do this step, meaning we do this step next
        balance_after: i64,  // Do this step, meaning we do this step next
        event_id: String,    // Do this step, meaning we do this step next
        reason: String,      // Do this step, meaning we do this step next
        created_at: Option<laravel::time::Timestamp>,
    } // Close the box for this step, meaning we do this step next

    let rows: Vec<Row> = db::table("point_ledger") // Do this step, meaning we do this step next
        .filter(col("wallet_id").eq(wallet_id)) // Do this step, meaning we do this step next
        .select([
            // Only pick out these specific columns, meaning we do this step next
            "id",             // Do this step, meaning we do this step next
            "entry_type",     // Do this step, meaning we do this step next
            "amount",         // Do this step, meaning we do this step next
            "balance_before", // Do this step, meaning we do this step next
            "balance_after",  // Do this step, meaning we do this step next
            "event_id",       // Do this step, meaning we do this step next
            "reason",         // Do this step, meaning we do this step next
            "created_at",
        ]) // Do this step, meaning we do this step next
        .order_by("id") // Do this step, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let mut items: Vec<LedgerEntryView> = rows // Save this info in a labeled sticky note, meaning we do this step next
        .into_iter() // Do this step, meaning we do this step next
        .map(|r| LedgerEntryView {
            // Do this step, meaning we do this step next
            id: r.id,                         // Do this step, meaning we do this step next
            entry_type: r.entry_type,         // Do this step, meaning we do this step next
            amount: r.amount,                 // Do this step, meaning we do this step next
            balance_before: r.balance_before, // Do this step, meaning we do this step next
            balance_after: r.balance_after,   // Do this step, meaning we do this step next
            event_id: r.event_id,             // Do this step, meaning we do this step next
            reason: r.reason,                 // Do this step, meaning we do this step next
            created_at: r.created_at.map(|t| t.to_string()).unwrap_or_default(), // Execute this step, like running the next instruction in the recipe
        }) // Do this step, meaning we do this step next
        .collect(); // Do this step, meaning we do this step next
    items.reverse(); // Execute this step, like running the next instruction in the recipe

    Ok(Response::new(laravel::http::Json(json!({ "history": items })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `claim_checkin`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn claim_checkin(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };

    let checkin_days: Vec<i64> = get_rule_json("daily_checkin")
        .await
        .and_then(|v| {
            v.get("days")
                .and_then(|d| d.as_array().map(|arr| arr.iter().filter_map(|x| x.as_i64()).collect()))
        })
        .filter(|v: &Vec<i64>| v.len() == 7)
        .unwrap_or_else(|| vec![5, 7, 9, 12, 14, 17, 20]);
    let rewards = checkin_days; // Save this info in a labeled sticky note, meaning we do this step next

    let result = db::transaction(async |_| {
        // Save this info in a labeled sticky note, meaning we do this step next
        let wallet_id: i64 = db::table("wallets") // Do this step, meaning we do this step next
            .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
            .select(["id"]) // Do this step, meaning we do this step next
            .first() // Grab just the first matching row, meaning we do this step next
            .await? // Wait patiently until the task finishes, meaning we do this step next
            .ok_or_else(|| laravel::Error::msg("wallet not found"))?; // Do this step, meaning we do this step next

        let today = laravel::time::Timestamp::now().format("%Y-%m-%d"); // Save this info in a labeled sticky note, meaning we do this step next
        let yesterday = (laravel::time::Timestamp::now() - std::time::Duration::from_secs(86400)).format("%Y-%m-%d");
        let current_streak: Option<i32> = db::table("checkin_streaks") // Do this step, meaning we do this step next
            .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
            .select(["current_streak"]) // Do this step, meaning we do this step next
            .lock_for_update() // Put our hand on the piggy bank so nobody else touches it, meaning we do this step next
            .first() // Grab just the first matching row, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next

        let already_today = db::table("checkin_streaks")
            .filter(col("user_id").eq(user_id))
            .filter(col("last_checkin_date").eq(today.as_str()))
            .select(["id"])
            .first::<i64>()
            .await?
            .is_some();

        if already_today {
            return Err(laravel::Error::msg("already checked in today")); // Stop here and send this answer back right away, meaning we do this step next
        }

        let checked_in_yesterday = db::table("checkin_streaks")
            .filter(col("user_id").eq(user_id))
            .filter(col("last_checkin_date").eq(yesterday.as_str()))
            .select(["id"])
            .first::<i64>()
            .await?
            .is_some();

        let (has_streak, next_streak) = match current_streak {
            // Save this info in a labeled sticky note, meaning we do this step next
            Some(s) if checked_in_yesterday => (true, ((s % 7) + 1).max(1)), // Do this step, meaning we do this step next
            Some(_) => (true, 1),                                            // Missed a day, reset streak to 1
            None => (false, 1), // Do this step, meaning we do this step next
        }; // Close the box for this step, meaning we do this step next

        let points = rewards[(next_streak - 1) as usize]; // Save this info in a labeled sticky note, meaning we do this step next
        let event_id = format!("checkin:{user_id}:{today}"); // Save this info in a labeled sticky note, meaning we do this step next

        credit_points(
            // Do this step, meaning we do this step next
            wallet_id,                                    // Do this step, meaning we do this step next
            points,                                       // Do this step, meaning we do this step next
            &event_id,                                    // Do this step, meaning we do this step next
            &format!("Daily check-in day {next_streak}"), // Do this step, meaning we do this step next
            None,                                         // Do this step, meaning we do this step next
            true,                                         // Do this step, meaning we do this step next
            90,                                           // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await // Wait patiently until the task finishes, meaning we do this step next
        .map_err(|e| laravel::Error::msg(e.to_string()))?; // Do this step, meaning we do this step next

        if has_streak {
            // Ask a yes/no question before moving on, meaning we do this step next
            db::table("checkin_streaks") // Do this step, meaning we do this step next
                .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
                .update(
                    values! { // Change the saved info in the notebook, meaning we do this step next
                        "current_streak": next_streak, // Do this step, meaning we do this step next
                        "last_checkin_date": today.as_str(), // Do this step, meaning we do this step next
                    },
                ) // Do this step, meaning we do this step next
                .await?; // Wait patiently until the task finishes, meaning we do this step next
        } else {
            // Do this step, meaning we do this step next
            db::table("checkin_streaks") // Do this step, meaning we do this step next
                .insert(
                    values! { // Write a brand-new line in the notebook, meaning we do this step next
                        "user_id": user_id, // Do this step, meaning we do this step next
                        "current_streak": next_streak, // Do this step, meaning we do this step next
                        "last_checkin_date": today.as_str(), // Do this step, meaning we do this step next
                    },
                ) // Do this step, meaning we do this step next
                .await?; // Wait patiently until the task finishes, meaning we do this step next
        } // Close the box for this step, meaning we do this step next

        Ok(CheckInResponse {
            // Do this step, meaning we do this step next
            streak_day: next_streak, // Do this step, meaning we do this step next
            points_earned: points,   // Do this step, meaning we do this step next
        }) // Do this step, meaning we do this step next
    }) // Do this step, meaning we do this step next
    .await; // Wait patiently until the task finishes, meaning we do this step next

    match result {
        // Pick the right path based on what happened, meaning we do this step next
        Ok(res) => Ok(Response::new(laravel::http::Json(json!(res)))), // Do this step, meaning we do this step next
        Err(e) => Ok(Response::new(laravel::http::Json(json!({ "error": e.to_string() }))).with_status(400)), // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `start_ad`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn start_ad(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };

    let today_start = format!("{} 00:00:00", laravel::time::Timestamp::now().format("%Y-%m-%d")); // Save this info in a labeled sticky note, meaning we do this step next
    let today_ads: u64 = db::table("ad_views") // Do this step, meaning we do this step next
        .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
        .filter(col("status").eq("credited")) // Do this step, meaning we do this step next
        .filter(col("confirmed_at").ge(today_start.as_str())) // Do this step, meaning we do this step next
        .count() // Count how many rows match, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let ad_max_per_day = get_rule_json("rewarded_ad")
        .await
        .and_then(|v| v.get("max_per_day").and_then(|x| x.as_u64()))
        .unwrap_or(5);

    if today_ads >= ad_max_per_day {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(
            json!({ // Stop here and send this answer back right away, meaning we do this step next
                "error": format!("Daily limit of {ad_max_per_day} rewarded ads reached") // Do this step, meaning we do this step next
            }),
        )) // Do this step, meaning we do this step next
        .with_status(429)); // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let provider = MockAdProvider; // Save this info in a labeled sticky note, meaning we do this step next
    let ad = provider.start_ad(user_id); // Save this info in a labeled sticky note, meaning we do this step next
    let now = laravel::time::Timestamp::now(); // Save this info in a labeled sticky note, meaning we do this step next
    let expires_at = now + std::time::Duration::from_secs(24 * 3600); // Save this info in a labeled sticky note, meaning we do this step next

    let ad_view_id = db::table("ad_views") // Do this step, meaning we do this step next
        .insert_get_id(
            // Write a brand-new line in the notebook, meaning we do this step next
            values! { // Do this step, meaning we do this step next
                "user_id": user_id, // Do this step, meaning we do this step next
                "provider": ad.provider.as_str(), // Do this step, meaning we do this step next
                "external_ad_id": ad.external_ad_id.as_str(), // Do this step, meaning we do this step next
                "status": "started", // Do this step, meaning we do this step next
                "started_at": now, // Do this step, meaning we do this step next
                "expires_at": expires_at, // Do this step, meaning we do this step next
            }, // Close the box for this step, meaning we do this step next
            "id", // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ // Send the final answer back to the screen, meaning we do this step next
            "ad_view_id": ad_view_id, // Do this step, meaning we do this step next
            "provider": ad.provider, // Do this step, meaning we do this step next
            "external_ad_id": ad.external_ad_id, // Do this step, meaning we do this step next
            "reward_points": ad.reward_points, // Do this step, meaning we do this step next
        }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[laravel::input]
pub struct CompleteAdInput {
    pub external_ad_id: String,
}

pub async fn complete_ad(req: Request) -> laravel::Result<Response> {
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };
    let input: CompleteAdInput = req.json()?;

    #[derive(db::FromRow)]
    struct AdCompleteRow {
        id: i64,
        user_id: i64,
        status: String,
        started_at: laravel::time::Timestamp,
    }

    let ad_view: Option<AdCompleteRow> = db::table("ad_views")
        .filter(col("external_ad_id").eq(input.external_ad_id.as_str()))
        .select(["id", "user_id", "status", "started_at"])
        .first()
        .await?;

    let Some(ad_view) = ad_view else {
        return Ok(Response::new(laravel::http::Json(json!({ "error": "ad_view not found" }))).with_status(404));
    };

    if ad_view.user_id != user_id {
        return Ok(Response::new(laravel::http::Json(json!({ "error": "Forbidden" }))).with_status(403));
    }

    if ad_view.status == "credited" {
        return Ok(Response::new(laravel::http::Json(json!({ "status": "already_credited" }))));
    }

    let elapsed = laravel::time::Timestamp::now().as_second() - ad_view.started_at.as_second();
    if elapsed < 3 {
        return Ok(Response::new(laravel::http::Json(
            json!({ "error": "Ad not watched long enough" }),
        ))
        .with_status(400));
    }

    let ad_pts = get_rule_json("rewarded_ad")
        .await
        .and_then(|v| v.get("points").and_then(|x| x.as_i64()))
        .unwrap_or(10);

    db::transaction(async |_| {
        let wallet_id: i64 = db::table("wallets")
            .filter(col("user_id").eq(user_id))
            .select(["id"])
            .first()
            .await?
            .ok_or_else(|| laravel::Error::msg("wallet not found"))?;
        let event_id = format!("ad:{}", input.external_ad_id);
        credit_points(
            wallet_id,
            ad_pts,
            &event_id,
            "Rewarded ad completion",
            None,
            true,
            90,
        )
        .await
        .map_err(|e| laravel::Error::msg(e.to_string()))?;
        db::table("ad_views")
            .filter(col("id").eq(ad_view.id))
            .update(values! {
                "status": "credited",
                "confirmed_at": laravel::time::Timestamp::now(),
            })
            .await?;
        Ok::<(), laravel::Error>(())
    })
    .await?;

    Ok(Response::new(laravel::http::Json(
        json!({ "status": "credited", "points_earned": ad_pts }),
    )))
}

// Async HTTP/service handler `ad_callback`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn ad_callback(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let input: AdCallbackInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next
    let provider = MockAdProvider; // Save this info in a labeled sticky note, meaning we do this step next

    let status = match provider.verify_callback(&input.external_ad_id, &input.signature) {
        // Save this info in a labeled sticky note, meaning we do this step next
        AdVerifyResult::Confirmed => "confirmed", // Do this step, meaning we do this step next
        AdVerifyResult::Pending => "pending",     // Do this step, meaning we do this step next
        AdVerifyResult::Rejected => {
            // Do this step, meaning we do this step next
            return Ok(Response::new(laravel::http::Json(json!({ "error": "invalid signature" }))).with_status(403)); // Stop here and send this answer back right away, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    let ad_view: Option<AdViewRow> = db::table("ad_views") // Do this step, meaning we do this step next
        .filter(col("external_ad_id").eq(input.external_ad_id.as_str())) // Do this step, meaning we do this step next
        .select(["id", "user_id", "status"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let Some(ad_view) = ad_view else {
        // Save this info in a labeled sticky note, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "error": "ad_view not found" }))).with_status(404)); // Stop here and send this answer back right away, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    if ad_view.status == "credited" {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(
            json!({ "status": "already_credited" }),
        ))); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    if status == "pending" {
        // Ask a yes/no question before moving on, meaning we do this step next
        db::table("ad_views") // Do this step, meaning we do this step next
            .filter(col("id").eq(ad_view.id)) // Do this step, meaning we do this step next
            .update(values! { "status": "pending" }) // Do this step, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "status": "pending" })))); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let today_start = format!("{} 00:00:00", laravel::time::Timestamp::now().format("%Y-%m-%d")); // Save this info in a labeled sticky note, meaning we do this step next
    let today_ads: u64 = db::table("ad_views") // Do this step, meaning we do this step next
        .filter(col("user_id").eq(ad_view.user_id)) // Do this step, meaning we do this step next
        .filter(col("status").eq("credited")) // Do this step, meaning we do this step next
        .filter(col("confirmed_at").ge(today_start.as_str())) // Do this step, meaning we do this step next
        .count() // Count how many rows match, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let ad_max_per_day = get_rule_json("rewarded_ad")
        .await
        .and_then(|v| v.get("max_per_day").and_then(|x| x.as_u64()))
        .unwrap_or(5);

    if today_ads >= ad_max_per_day {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(
            json!({ // Stop here and send this answer back right away, meaning we do this step next
                "error": format!("Daily limit of {ad_max_per_day} rewarded ads reached") // Do this step, meaning we do this step next
            }),
        )) // Do this step, meaning we do this step next
        .with_status(429)); // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let ad_pts = get_rule_json("rewarded_ad")
        .await
        .and_then(|v| v.get("points").and_then(|x| x.as_i64()))
        .unwrap_or(10);

    db::transaction(async |_| {
        // Do this step, meaning we do this step next
        let wallet_id: i64 = db::table("wallets") // Do this step, meaning we do this step next
            .filter(col("user_id").eq(ad_view.user_id)) // Do this step, meaning we do this step next
            .select(["id"]) // Do this step, meaning we do this step next
            .first() // Grab just the first matching row, meaning we do this step next
            .await? // Wait patiently until the task finishes, meaning we do this step next
            .ok_or_else(|| laravel::Error::msg("wallet not found"))?; // Do this step, meaning we do this step next

        let event_id = format!("ad:{}", input.external_ad_id); // Save this info in a labeled sticky note, meaning we do this step next
        credit_points(
            wallet_id,
            ad_pts,
            &event_id,                // Do this step, meaning we do this step next
            "Rewarded ad completion", // Do this step, meaning we do this step next
            None,                     // Do this step, meaning we do this step next
            true,                     // Do this step, meaning we do this step next
            90,                       // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await // Wait patiently until the task finishes, meaning we do this step next
        .map_err(|e| laravel::Error::msg(e.to_string()))?; // Do this step, meaning we do this step next

        db::table("ad_views") // Do this step, meaning we do this step next
            .filter(col("id").eq(ad_view.id)) // Do this step, meaning we do this step next
            .update(
                values! { // Change the saved info in the notebook, meaning we do this step next
                    "status": "credited", // Do this step, meaning we do this step next
                    "confirmed_at": laravel::time::Timestamp::now(), // Do this step, meaning we do this step next
                },
            ) // Do this step, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next

        Ok(()) // Do this step, meaning we do this step next
    }) // Do this step, meaning we do this step next
    .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ "status": "credited", "points_earned": ad_pts }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `redeem_episode`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn redeem_episode(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };

    let Some(idempotency_key) = req.header("idempotency-key").map(str::to_string) else {
        // Peek at the secret note (header) sent by the browser, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(
            json!({ "error": "Idempotency-Key header is required" }),
        ))
        .with_status(400)); // Stop here and send this answer back right away, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    let scoped_key = format!("u{user_id}:{idempotency_key}");
    let input: RedeemInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    let result = db::transaction(async |_| {
        // Save this info in a labeled sticky note, meaning we do this step next
        let wallet_id: i64 = db::table("wallets") // Do this step, meaning we do this step next
            .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
            .select(["id"]) // Do this step, meaning we do this step next
            .first() // Grab just the first matching row, meaning we do this step next
            .await? // Wait patiently until the task finishes, meaning we do this step next
            .ok_or_else(|| laravel::Error::msg("wallet not found"))?; // Do this step, meaning we do this step next

        let already_unlocked = db::table("episode_unlocks")
            .filter(col("user_id").eq(user_id))
            .filter(col("episode_id").eq(input.episode_id))
            .select(["id"])
            .first::<i64>()
            .await?
            .is_some();
        if already_unlocked {
            return Err(laravel::Error::msg("already unlocked"));
        }

        let season_id: Option<i64> = db::table("episodes") // Do this step, meaning we do this step next
            .filter(col("id").eq(input.episode_id)) // Do this step, meaning we do this step next
            .select(["season_id"]) // Do this step, meaning we do this step next
            .first() // Grab just the first matching row, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next

        let drama_id: Option<i64> = if let Some(sid) = season_id {
            // Save this info in a labeled sticky note, meaning we do this step next
            db::table("seasons") // Do this step, meaning we do this step next
                .filter(col("id").eq(sid)) // Do this step, meaning we do this step next
                .select(["drama_id"]) // Do this step, meaning we do this step next
                .first() // Grab just the first matching row, meaning we do this step next
                .await? // Wait patiently until the task finishes, meaning we do this step next
        } else {
            // Do this step, meaning we do this step next
            None // Do this step, meaning we do this step next
        }; // Close the box for this step, meaning we do this step next

        #[derive(db::FromRow)]
        struct DramaCostRow {
            is_premium: bool,
            unlock_cost_points: i64,
        }
        let drama_info: Option<DramaCostRow> = if let Some(did) = drama_id {
            db::table("dramas")
                .filter(col("id").eq(did))
                .select(["is_premium", "unlock_cost_points"])
                .first()
                .await?
        } else {
            None
        };
        let Some(d_info) = drama_info else {
            return Err(laravel::Error::msg("title not found"));
        };
        if !d_info.is_premium || d_info.unlock_cost_points <= 0 {
            return Err(laravel::Error::msg("title is already free"));
        }
        let cost = d_info.unlock_cost_points;

        let res = spend_points_fifo(
            // Do this step, meaning we do this step next
            user_id,                                         // Do this step, meaning we do this step next
            wallet_id,                                       // Do this step, meaning we do this step next
            input.episode_id,                                // Do this step, meaning we do this step next
            cost,                                            // Do this step, meaning we do this step next
            &scoped_key,                                     // Do this step, meaning we do this step next
            &format!("Unlock episode {}", input.episode_id), // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await // Wait patiently until the task finishes, meaning we do this step next
        .map_err(|e| laravel::Error::msg(e.to_string()))?; // Do this step, meaning we do this step next

        if let Some(did) = drama_id {
            let season_ids: Vec<i64> = db::table("seasons")
                .filter(col("drama_id").eq(did))
                .select(["id"])
                .get()
                .await?;
            for sid in season_ids {
                let ep_ids: Vec<i64> = db::table("episodes")
                    .filter(col("season_id").eq(sid))
                    .select(["id"])
                    .get()
                    .await?;
                for ep_id in ep_ids {
                    if ep_id != input.episode_id {
                        let _ = db::table("episode_unlocks")
                            .insert(values! {
                                "user_id": user_id,
                                "episode_id": ep_id,
                                "redemption_id": res.redemption_id,
                            })
                            .await;
                    }
                }
            }
        }

        Ok(res)
    }) // Do this step, meaning we do this step next
    .await; // Wait patiently until the task finishes, meaning we do this step next

    match result {
        // Pick the right path based on what happened, meaning we do this step next
        Ok(res) => Ok(Response::new(laravel::http::Json(json!(res)))), // Do this step, meaning we do this step next
        Err(e) => Ok(Response::new(laravel::http::Json(json!({ "error": e.to_string() }))).with_status(400)), // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

pub async fn referral_summary(req: Request) -> laravel::Result<Response> {
    // Define an async function, like a task that can wait for the database without freezing
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };

    let month_start = format!("{}-01 00:00:00", laravel::time::Timestamp::now().format("%Y-%m")); // Create a variable, like saving a value in a labeled box
    let monthly_count = db::table("referrals") // Create a variable, like saving a value in a labeled box
        .filter(col("referrer_id").eq(user_id)) // Filter rows, like saying only give me the ones that match
        .filter(col("created_at").ge(month_start.as_str())) // Filter rows, like saying only give me the ones that match
        .count() // Execute this step, like running the next instruction in the recipe
        .await?; // Wait for the async database call, like pausing until the answer comes back

    let token = if let Some(existing) = db::table("referral_invites") // Create a variable, like saving a value in a labeled box
        .filter(col("referrer_id").eq(user_id)) // Filter rows, like saying only give me the ones that match
        .filter(col("used_by_user_id").is_null()) // Filter rows, like saying only give me the ones that match
        .select(["token"]) // Select columns, like choosing which fields to read
        .first::<String>() // Execute this step, like running the next instruction in the recipe
        .await?
    // Wait for the async database call, like pausing until the answer comes back
    {
        // Start of a code block, like opening a folder for these steps
        existing // Execute this step, like running the next instruction in the recipe
    } else {
        // Execute this step, like running the next instruction in the recipe
        let new_token = format!("inv_{user_id}_{}", laravel::time::Timestamp::now().as_second()); // Create a variable, like saving a value in a labeled box
        db::table("referral_invites") // Execute this step, like running the next instruction in the recipe
            .insert(
                values! { // Execute this step, like running the next instruction in the recipe
                    "referrer_id": user_id, // Execute this step, like running the next instruction in the recipe
                    "token": new_token.as_str(), // Execute this step, like running the next instruction in the recipe
                    "created_at": laravel::time::Timestamp::now(), // Execute this step, like running the next instruction in the recipe
                },
            ) // Execute this step, like running the next instruction in the recipe
            .await?; // Wait for the async database call, like pausing until the answer comes back
        new_token // Execute this step, like running the next instruction in the recipe
    }; // End of the code block, like closing the folder

    let monthly_limit = get_rule_json("referral_bonus")
        .await
        .and_then(|v| {
            v.get("max_per_month")
                .or_else(|| v.get("max_per_day"))
                .and_then(|x| x.as_u64())
        })
        .unwrap_or(5);

    Ok(Response::new(laravel::http::Json(
        json!({ // Return success, like handing back the finished result
            "referral_code": token, // Execute this step, like running the next instruction in the recipe
            "referral_link": format!("http://localhost:3000/register?ref={token}"),
            "monthly_count": monthly_count, // Execute this step, like running the next instruction in the recipe
            "monthly_limit": monthly_limit, // Execute this step, like running the next instruction in the recipe
        }),
    ))) // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder

async fn get_rule_json(code: &str) -> Option<serde_json::Value> {
    let raw: Option<String> = db::table("reward_rules")
        .filter(col("code").eq(code))
        .filter(col("is_active").eq(true))
        .select(["config_json"])
        .first()
        .await
        .ok()
        .flatten();
    raw.and_then(|s| serde_json::from_str(&s).ok())
}
