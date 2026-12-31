use laravel::db::{self, col, values}; // Grab the tools we need from the toolbox, meaning we do this step next

use super::models::EntryType; // Grab the tools we need from the toolbox, meaning we do this step next
use super::service::PointsError; // Grab the tools we need from the toolbox, meaning we do this step next

#[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `DueBatch` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
struct DueBatch {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    id: i64,               // Do this step, meaning we do this step next
    wallet_id: i64,        // Do this step, meaning we do this step next
    remaining_amount: i64, // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `WalletLock` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
struct WalletLock {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    available_balance: i64,                      // Do this step, meaning we do this step next
    frozen_at: Option<laravel::time::Timestamp>, // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `expire_due_batches`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn expire_due_batches() -> Result<u64, PointsError> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let now = laravel::time::Timestamp::now(); // Save this info in a labeled sticky note, meaning we do this step next
    let due_batches: Vec<DueBatch> = db::table("point_batches") // Do this step, meaning we do this step next
        .filter(col("expirable").eq(true)) // Do this step, meaning we do this step next
        .filter(col("remaining_amount").gt(0)) // Do this step, meaning we do this step next
        .filter(col("expires_at").le(now)) // Do this step, meaning we do this step next
        .select(["id", "wallet_id", "remaining_amount"]) // Do this step, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let mut expired_count = 0_u64; // Save this info in a labeled sticky note, meaning we do this step next
    for batch in due_batches {
        // Do this once for every item in the list, meaning we do this step next
        let did_expire = db::transaction(async |_| {
            // Save this info in a labeled sticky note, meaning we do this step next
            let event_id = format!("expire:batch:{}", batch.id); // Save this info in a labeled sticky note, meaning we do this step next
            if db::table("point_ledger") // Do this step, meaning we do this step next
                .filter(col("event_id").eq(event_id.as_str())) // Do this step, meaning we do this step next
                .select(["id"]) // Do this step, meaning we do this step next
                .first::<i64>() // Do this step, meaning we do this step next
                .await? // Wait patiently until the task finishes, meaning we do this step next
                .is_some()
            // Do this step, meaning we do this step next
            {
                // Open the box for this step, meaning we do this step next
                return Ok::<bool, laravel::Error>(false); // Stop here and send this answer back right away, meaning we do this step next
            } // Close the box for this step, meaning we do this step next

            let Some(wallet) = db::table("wallets") // Do this step, meaning we do this step next
                .filter(col("id").eq(batch.wallet_id)) // Do this step, meaning we do this step next
                .select(["available_balance", "frozen_at"]) // Do this step, meaning we do this step next
                .lock_for_update() // Put our hand on the piggy bank so nobody else touches it, meaning we do this step next
                .first::<WalletLock>() // Do this step, meaning we do this step next
                .await?
            // Wait patiently until the task finishes, meaning we do this step next
            else {
                // Otherwise, do this instead, meaning we do this step next
                return Ok(false); // Stop here and send this answer back right away, meaning we do this step next
            }; // Close the box for this step, meaning we do this step next

            if wallet.frozen_at.is_some() {
                // Ask a yes/no question before moving on, meaning we do this step next
                return Ok(false); // Stop here and send this answer back right away, meaning we do this step next
            } // Close the box for this step, meaning we do this step next

            let deduct = batch.remaining_amount; // Save this info in a labeled sticky note, meaning we do this step next
            let balance_before = wallet.available_balance; // Save this info in a labeled sticky note, meaning we do this step next
            let balance_after = balance_before - deduct; // Save this info in a labeled sticky note, meaning we do this step next

            db::table("point_batches") // Do this step, meaning we do this step next
                .filter(col("id").eq(batch.id)) // Do this step, meaning we do this step next
                .update(values! { "remaining_amount": 0_i64 }) // Do this step, meaning we do this step next
                .await?; // Wait patiently until the task finishes, meaning we do this step next

            db::table("wallets") // Do this step, meaning we do this step next
                .filter(col("id").eq(batch.wallet_id)) // Do this step, meaning we do this step next
                .update(values! { "available_balance": balance_after }) // Do this step, meaning we do this step next
                .await?; // Wait patiently until the task finishes, meaning we do this step next

            db::table("point_ledger") // Do this step, meaning we do this step next
                .insert(
                    values! { // Write a brand-new line in the notebook, meaning we do this step next
                        "wallet_id": batch.wallet_id, // Do this step, meaning we do this step next
                        "entry_type": EntryType::Expired.as_str(), // Do this step, meaning we do this step next
                        "amount": -deduct, // Do this step, meaning we do this step next
                        "balance_before": balance_before, // Do this step, meaning we do this step next
                        "balance_after": balance_after, // Do this step, meaning we do this step next
                        "event_id": event_id.as_str(), // Do this step, meaning we do this step next
                        "reason": "Points batch expired after 90 days", // Do this step, meaning we do this step next
                        "batch_id": batch.id, // Do this step, meaning we do this step next
                    },
                ) // Do this step, meaning we do this step next
                .await?; // Wait patiently until the task finishes, meaning we do this step next

            Ok(true) // Do this step, meaning we do this step next
        }) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

        if did_expire {
            // Ask a yes/no question before moving on, meaning we do this step next
            expired_count += 1; // Do this step, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    Ok(expired_count) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `warn_expiring_batches`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn warn_expiring_batches() -> Result<(u64, u64), PointsError> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let now = laravel::time::Timestamp::now(); // Save this info in a labeled sticky note, meaning we do this step next
    let in_14d = now + std::time::Duration::from_secs(14 * 86400); // Save this info in a labeled sticky note, meaning we do this step next
    let in_3d = now + std::time::Duration::from_secs(3 * 86400); // Save this info in a labeled sticky note, meaning we do this step next

    let warned_14d = db::table("point_batches") // Do this step, meaning we do this step next
        .filter(col("expirable").eq(true)) // Do this step, meaning we do this step next
        .filter(col("remaining_amount").gt(0)) // Do this step, meaning we do this step next
        .filter(col("expires_at").le(in_14d)) // Do this step, meaning we do this step next
        .filter(col("warned_14d_at").is_null()) // Do this step, meaning we do this step next
        .update(values! { "warned_14d_at": now }) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let warned_3d = db::table("point_batches") // Do this step, meaning we do this step next
        .filter(col("expirable").eq(true)) // Do this step, meaning we do this step next
        .filter(col("remaining_amount").gt(0)) // Do this step, meaning we do this step next
        .filter(col("expires_at").le(in_3d)) // Do this step, meaning we do this step next
        .filter(col("warned_3d_at").is_null()) // Do this step, meaning we do this step next
        .update(values! { "warned_3d_at": now }) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok((warned_14d as u64, warned_3d as u64)) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next
