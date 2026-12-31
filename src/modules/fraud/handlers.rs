use laravel::db::{self, col, values}; // Grab the tools we need from the toolbox, meaning we do this step next
use laravel::prelude::*; // Grab the tools we need from the toolbox, meaning we do this step next
use serde_json::json; // Grab the tools we need from the toolbox, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `ResolveFraudInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct ResolveFraudInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub decision: String, // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `queue`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn queue(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = crate::modules::admin::handlers::require_admin(&req).await {
        return Ok(resp);
    }
    #[derive(db::FromRow, serde::Serialize)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `FraudRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct FraudRow {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        id: i64,                          // Do this step, meaning we do this step next
        user_id: i64,                     // Do this step, meaning we do this step next
        signal_type: String,              // Do this step, meaning we do this step next
        fingerprint_hash: Option<String>, // Do this step, meaning we do this step next
        rule_code: Option<String>,        // Do this step, meaning we do this step next
        status: String,                   // Do this step, meaning we do this step next
        held_points: i64,                 // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let items: Vec<FraudRow> = db::table("fraud_signals") // Do this step, meaning we do this step next
        .filter(col("status").eq("pending_review")) // Do this step, meaning we do this step next
        .select([
            // Only pick out these specific columns, meaning we do this step next
            "id",               // Do this step, meaning we do this step next
            "user_id",          // Do this step, meaning we do this step next
            "signal_type",      // Do this step, meaning we do this step next
            "fingerprint_hash", // Do this step, meaning we do this step next
            "rule_code",        // Do this step, meaning we do this step next
            "status",           // Do this step, meaning we do this step next
            "held_points",      // Do this step, meaning we do this step next
        ]) // Do this step, meaning we do this step next
        .order_by("id") // Do this step, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(json!({ "queue": items })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `resolve`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn resolve(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let admin_id = match crate::modules::admin::handlers::require_admin(&req).await {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };
    let signal_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next
    let input: ResolveFraudInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    let status = if input.decision == "approve" {
        // Save this info in a labeled sticky note, meaning we do this step next
        "approved" // Do this step, meaning we do this step next
    } else {
        // Do this step, meaning we do this step next
        "rejected" // Do this step, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    db::table("fraud_signals") // Do this step, meaning we do this step next
        .filter(col("id").eq(signal_id)) // Do this step, meaning we do this step next
        .update(
            values! { // Change the saved info in the notebook, meaning we do this step next
                "status": status, // Do this step, meaning we do this step next
                "reviewed_by": admin_id, // Do this step, meaning we do this step next
                "reviewed_at": laravel::time::Timestamp::now(), // Do this step, meaning we do this step next
            },
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ "id": signal_id, "status": status }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next
