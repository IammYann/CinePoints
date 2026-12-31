use laravel::db::{self, col}; // Grab the tools we need from the toolbox, meaning we do this step next
use laravel::prelude::*; // Grab the tools we need from the toolbox, meaning we do this step next
use serde_json::json; // Grab the tools we need from the toolbox, meaning we do this step next

// Async HTTP/service handler `daily_report`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn daily_report(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = crate::modules::admin::handlers::require_admin(&req).await {
        return Ok(resp);
    }
    let earned: i64 = db::table("point_ledger") // Do this step, meaning we do this step next
        .filter(col("entry_type").eq("earned")) // Do this step, meaning we do this step next
        .sum::<i64>("amount") // Do this step, meaning we do this step next
        .await? // Wait patiently until the task finishes, meaning we do this step next
        .unwrap_or(0); // Do this step, meaning we do this step next

    let spent: i64 = db::table("point_ledger") // Do this step, meaning we do this step next
        .filter(col("entry_type").eq("spent")) // Do this step, meaning we do this step next
        .sum::<i64>("amount") // Do this step, meaning we do this step next
        .await? // Wait patiently until the task finishes, meaning we do this step next
        .unwrap_or(0) // Do this step, meaning we do this step next
        .abs(); // Do this step, meaning we do this step next

    let expired: i64 = db::table("point_ledger") // Do this step, meaning we do this step next
        .filter(col("entry_type").eq("expired")) // Do this step, meaning we do this step next
        .sum::<i64>("amount") // Do this step, meaning we do this step next
        .await? // Wait patiently until the task finishes, meaning we do this step next
        .unwrap_or(0) // Do this step, meaning we do this step next
        .abs(); // Do this step, meaning we do this step next

    let adjusted: i64 = db::table("point_ledger")
        .filter(col("entry_type").eq("adjusted"))
        .sum::<i64>("amount")
        .await?
        .unwrap_or(0);

    let reversed: i64 = db::table("point_ledger")
        .filter(col("entry_type").eq("reversed"))
        .sum::<i64>("amount")
        .await?
        .unwrap_or(0);

    let pending: i64 = db::table("wallets").sum::<i64>("pending_balance").await?.unwrap_or(0);

    let outstanding = (earned - spent - expired + adjusted + reversed + pending).max(0); // Save this info in a labeled sticky note, meaning we do this step next
    let face_value_inr = (outstanding as f64) * (130.0 / 400.0); // 400 points = Rs 130

    let flagged_accounts: u64 = db::table("fraud_signals") // Do this step, meaning we do this step next
        .filter(col("status").eq("pending_review")) // Do this step, meaning we do this step next
        .count() // Count how many rows match, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ // Send the final answer back to the screen, meaning we do this step next
            "earned": earned, // Do this step, meaning we do this step next
            "spent": spent, // Do this step, meaning we do this step next
            "expired": expired, // Do this step, meaning we do this step next
            "outstanding_liability_points": outstanding, // Do this step, meaning we do this step next
            "outstanding_liability_inr": face_value_inr, // Do this step, meaning we do this step next
            "flagged_accounts": flagged_accounts, // Do this step, meaning we do this step next
        }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `weekly_report`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn weekly_report(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = crate::modules::admin::handlers::require_admin(&req).await {
        return Ok(resp);
    }
    let points_group: u64 = db::table("users") // Do this step, meaning we do this step next
        .filter(col("ab_group").eq("points")) // Do this step, meaning we do this step next
        .count() // Count how many rows match, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let control_group: u64 = db::table("users") // Do this step, meaning we do this step next
        .filter(col("ab_group").eq("control")) // Do this step, meaning we do this step next
        .count() // Count how many rows match, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ // Send the final answer back to the screen, meaning we do this step next
            "ab_groups": { // Do this step, meaning we do this step next
                "points": points_group, // Do this step, meaning we do this step next
                "control": control_group, // Do this step, meaning we do this step next
            } // Close the box for this step, meaning we do this step next
        }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next
