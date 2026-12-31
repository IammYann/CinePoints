use laravel::db::{self, col}; // Grab the tools we need from the toolbox, meaning we do this step next
use laravel::prelude::*; // Grab the tools we need from the toolbox, meaning we do this step next
use serde_json::json; // Grab the tools we need from the toolbox, meaning we do this step next

// Async HTTP/service handler `daily_report`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn daily_report(_req: Request) -> laravel::Result<Response> { // Create a helper that can wait for slow tasks, meaning we do this step next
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

    let outstanding = earned - spent - expired; // Save this info in a labeled sticky note, meaning we do this step next
    let face_value_usd = (outstanding as f64) * 0.0025; // Save this info in a labeled sticky note, meaning we do this step next

    let flagged_accounts: u64 = db::table("fraud_signals") // Do this step, meaning we do this step next
        .filter(col("status").eq("pending_review")) // Do this step, meaning we do this step next
        .count() // Count how many rows match, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(json!({ // Send the final answer back to the screen, meaning we do this step next
        "earned": earned, // Do this step, meaning we do this step next
        "spent": spent, // Do this step, meaning we do this step next
        "expired": expired, // Do this step, meaning we do this step next
        "outstanding_liability_points": outstanding, // Do this step, meaning we do this step next
        "outstanding_liability_usd": face_value_usd, // Do this step, meaning we do this step next
        "flagged_accounts": flagged_accounts, // Do this step, meaning we do this step next
    })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `weekly_report`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn weekly_report(_req: Request) -> laravel::Result<Response> { // Create a helper that can wait for slow tasks, meaning we do this step next
    let points_group: u64 = db::table("users") // Do this step, meaning we do this step next
        .filter(col("ab_group").eq("points")) // Do this step, meaning we do this step next
        .count() // Count how many rows match, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let control_group: u64 = db::table("users") // Do this step, meaning we do this step next
        .filter(col("ab_group").eq("control")) // Do this step, meaning we do this step next
        .count() // Count how many rows match, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(json!({ // Send the final answer back to the screen, meaning we do this step next
        "ab_groups": { // Do this step, meaning we do this step next
            "points": points_group, // Do this step, meaning we do this step next
            "control": control_group, // Do this step, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
    })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next
