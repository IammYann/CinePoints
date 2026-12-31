use laravel::db::{self, col, values}; // Grab the tools we need from the toolbox, meaning we do this step next
use laravel::prelude::Dates; // Import code from another module, like grabbing tools from a toolbox
use thiserror::Error; // Grab the tools we need from the toolbox, meaning we do this step next

use super::models::{EntryType, RedemptionResult}; // Grab the tools we need from the toolbox, meaning we do this step next

#[derive(Debug, Error)] // Special label that gives Rust superpowers, meaning we do this step next
// Enum `PointsError` representing a fixed set of possible values., meaning we do this step next
pub enum PointsError {
    // Make a multiple-choice list, meaning we do this step next
    #[error("wallet not found")] // Special label that gives Rust superpowers, meaning we do this step next
    WalletNotFound, // Do this step, meaning we do this step next
    #[error("wallet is frozen due to suspended account")]
    // Special label that gives Rust superpowers, meaning we do this step next
    WalletFrozen, // Do this step, meaning we do this step next
    #[error("insufficient points balance")] // Special label that gives Rust superpowers, meaning we do this step next
    InsufficientBalance, // Do this step, meaning we do this step next
    #[error("duplicate event_id")] // Special label that gives Rust superpowers, meaning we do this step next
    DuplicateEvent, // Do this step, meaning we do this step next
    #[error("database error: {0}")] // Special label that gives Rust superpowers, meaning we do this step next
    Database(String), // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

impl From<laravel::Error> for PointsError {
    // Teach this lunchbox how to do tricks, meaning we do this step next
    fn from(err: laravel::Error) -> Self {
        // Create a helper, meaning we do this step next
        Self::Database(err.to_string()) // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `WalletLockRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
struct WalletLockRow {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    available_balance: i64,                      // Do this step, meaning we do this step next
    frozen_at: Option<laravel::time::Timestamp>, // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `BatchRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
struct BatchRow {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    id: i64,               // Do this step, meaning we do this step next
    remaining_amount: i64, // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `ExistingRedemptionRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
struct ExistingRedemptionRow {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    id: i64,           // Do this step, meaning we do this step next
    points_spent: i64, // Do this step, meaning we do this step next
    status: String,    // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `create_wallet_for_user`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn create_wallet_for_user(user_id: i64) -> Result<i64, PointsError> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Some(id) = db::table("wallets") // Do this step, meaning we do this step next
        .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
        .select(["id"]) // Do this step, meaning we do this step next
        .first::<i64>() // Do this step, meaning we do this step next
        .await?
    // Wait patiently until the task finishes, meaning we do this step next
    {
        // Open the box for this step, meaning we do this step next
        return Ok(id); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let id = db::table("wallets") // Do this step, meaning we do this step next
        .insert_get_id(
            // Write a brand-new line in the notebook, meaning we do this step next
            values! { // Do this step, meaning we do this step next
                "user_id": user_id, // Do this step, meaning we do this step next
                "available_balance": 0_i64, // Do this step, meaning we do this step next
                "pending_balance": 0_i64, // Do this step, meaning we do this step next
            }, // Close the box for this step, meaning we do this step next
            "id", // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(id as i64) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `credit_points`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn credit_points(
    // Create a helper that can wait for slow tasks, meaning we do this step next
    wallet_id: i64,       // Do this step, meaning we do this step next
    amount: i64,          // Do this step, meaning we do this step next
    event_id: &str,       // Do this step, meaning we do this step next
    reason: &str,         // Do this step, meaning we do this step next
    rule_id: Option<i64>, // Do this step, meaning we do this step next
    expirable: bool,      // Do this step, meaning we do this step next
    expiry_days: i64,     // Do this step, meaning we do this step next
) -> Result<i64, PointsError> {
    // Do this step, meaning we do this step next
    if let Some(ledger_id) = db::table("point_ledger") // Do this step, meaning we do this step next
        .filter(col("event_id").eq(event_id)) // Do this step, meaning we do this step next
        .select(["id"]) // Do this step, meaning we do this step next
        .first::<i64>() // Do this step, meaning we do this step next
        .await?
    // Wait patiently until the task finishes, meaning we do this step next
    {
        // Open the box for this step, meaning we do this step next
        return Ok(ledger_id); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let wallet: WalletLockRow = db::table("wallets") // Do this step, meaning we do this step next
        .filter(col("id").eq(wallet_id)) // Do this step, meaning we do this step next
        .select(["available_balance", "frozen_at"]) // Do this step, meaning we do this step next
        .lock_for_update() // Put our hand on the piggy bank so nobody else touches it, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await? // Wait patiently until the task finishes, meaning we do this step next
        .ok_or(PointsError::WalletNotFound)?; // Do this step, meaning we do this step next

    if wallet.frozen_at.is_some() {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Err(PointsError::WalletFrozen); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let balance_before = wallet.available_balance; // Save this info in a labeled sticky note, meaning we do this step next
    let today_start = format!("{} 00:00:00", laravel::time::Timestamp::now().format("%Y-%m-%d")); // Create a variable, like saving a value in a labeled box
    let earned_today: i64 = db::table("point_ledger") // Create a variable, like saving a value in a labeled box
        .filter(col("wallet_id").eq(wallet_id)) // Filter rows, like saying only give me the ones that match
        .filter(col("entry_type").eq("earned")) // Filter rows, like saying only give me the ones that match
        .filter(col("created_at").ge(today_start.as_str())) // Filter rows, like saying only give me the ones that match
        .sum::<i64>("amount") // Execute this step, like running the next instruction in the recipe
        .await? // Wait for the async database call, like pausing until the answer comes back
        .unwrap_or(0); // Execute this step, like running the next instruction in the recipe

    let cap_raw: Option<String> = db::table("reward_rules")
        .filter(col("code").eq("daily_cap"))
        .filter(col("is_active").eq(true))
        .select(["config_json"])
        .first()
        .await
        .ok()
        .flatten();
    let daily_cap = cap_raw
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .and_then(|v| v.get("max_points_per_day").and_then(|x| x.as_i64()))
        .unwrap_or(100);

    let remaining_cap = (daily_cap - earned_today).max(0); // Create a variable, like saving a value in a labeled box
    let immediate = amount.min(remaining_cap); // Create a variable, like saving a value in a labeled box
    let overflow = amount - immediate; // Create a variable, like saving a value in a labeled box

    if overflow > 0 {
        // Conditional check, like asking a yes-or-no question before acting
        db::table("wallets") // Execute this step, like running the next instruction in the recipe
            .filter(col("id").eq(wallet_id)) // Filter rows, like saying only give me the ones that match
            .increment("pending_balance", overflow) // Execute this step, like running the next instruction in the recipe
            .await?; // Wait for the async database call, like pausing until the answer comes back
    } // End of the code block, like closing the folder

    if immediate <= 0 {
        // Conditional check, like asking a yes-or-no question before acting
        let ledger_id = db::table("point_ledger")
            .insert_get_id(
                values! {
                    "wallet_id": wallet_id,
                    "entry_type": EntryType::Earned.as_str(),
                    "amount": 0i64,
                    "balance_before": balance_before,
                    "balance_after": balance_before,
                    "event_id": event_id,
                    "reason": reason,
                    "rule_id": rule_id,
                    "batch_id": Option::<i64>::None,
                    "created_at": laravel::time::Timestamp::now(),
                },
                "id",
            )
            .await?;
        return Ok(ledger_id as i64); // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder

    let balance_after = balance_before + immediate; // Save this info in a labeled sticky note, meaning we do this step next
    let expires_at = laravel::time::Timestamp::now() + std::time::Duration::from_secs((expiry_days * 86400) as u64); // Save this info in a labeled sticky note, meaning we do this step next

    let batch_id = db::table("point_batches") // Do this step, meaning we do this step next
        .insert_get_id(
            // Write a brand-new line in the notebook, meaning we do this step next
            values! { // Do this step, meaning we do this step next
                "wallet_id": wallet_id, // Do this step, meaning we do this step next
                "rule_id": rule_id, // Do this step, meaning we do this step next
                "initial_amount": immediate, // Do this step, meaning we do this step next
                "remaining_amount": immediate, // Do this step, meaning we do this step next
                "source_type": "earned", // Do this step, meaning we do this step next
                "expirable": expirable, // Do this step, meaning we do this step next
                "expires_at": expires_at, // Do this step, meaning we do this step next
            }, // Close the box for this step, meaning we do this step next
            "id", // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    db::table("wallets") // Do this step, meaning we do this step next
        .filter(col("id").eq(wallet_id)) // Do this step, meaning we do this step next
        .update(values! { "available_balance": balance_after }) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let ledger_id = db::table("point_ledger") // Do this step, meaning we do this step next
        .insert_get_id(
            // Write a brand-new line in the notebook, meaning we do this step next
            values! { // Do this step, meaning we do this step next
                "wallet_id": wallet_id, // Do this step, meaning we do this step next
                "entry_type": EntryType::Earned.as_str(), // Do this step, meaning we do this step next
                "amount": immediate, // Do this step, meaning we do this step next
                "balance_before": balance_before, // Do this step, meaning we do this step next
                "balance_after": balance_after, // Do this step, meaning we do this step next
                "event_id": event_id, // Do this step, meaning we do this step next
                "reason": reason, // Do this step, meaning we do this step next
                "rule_id": rule_id, // Do this step, meaning we do this step next
                "batch_id": batch_id as i64, // Do this step, meaning we do this step next
                "created_at": laravel::time::Timestamp::now(), // Execute this step, like running the next instruction in the recipe
            }, // Close the box for this step, meaning we do this step next
            "id", // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(ledger_id as i64) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `spend_points_fifo`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn spend_points_fifo(
    // Create a helper that can wait for slow tasks, meaning we do this step next
    user_id: i64,          // Do this step, meaning we do this step next
    wallet_id: i64,        // Do this step, meaning we do this step next
    episode_id: i64,       // Do this step, meaning we do this step next
    amount: i64,           // Do this step, meaning we do this step next
    idempotency_key: &str, // Do this step, meaning we do this step next
    reason: &str,          // Do this step, meaning we do this step next
) -> Result<RedemptionResult, PointsError> {
    // Do this step, meaning we do this step next
    let existing: Option<ExistingRedemptionRow> = db::table("redemptions") // Do this step, meaning we do this step next
        .filter(col("idempotency_key").eq(idempotency_key)) // Do this step, meaning we do this step next
        .select(["id", "points_spent", "status"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let wallet: WalletLockRow = db::table("wallets") // Do this step, meaning we do this step next
        .filter(col("id").eq(wallet_id)) // Do this step, meaning we do this step next
        .select(["available_balance", "frozen_at"]) // Do this step, meaning we do this step next
        .lock_for_update() // Put our hand on the piggy bank so nobody else touches it, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await? // Wait patiently until the task finishes, meaning we do this step next
        .ok_or(PointsError::WalletNotFound)?; // Do this step, meaning we do this step next

    if let Some(redemption) = existing {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(RedemptionResult {
            // Stop here and send this answer back right away, meaning we do this step next
            redemption_id: redemption.id, // Do this step, meaning we do this step next
            episode_id,                   // Do this step, meaning we do this step next
            points_spent: redemption.points_spent, // Do this step, meaning we do this step next
            balance_after: wallet.available_balance, // Do this step, meaning we do this step next
            status: redemption.status,    // Do this step, meaning we do this step next
        }); // Close the box for this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    if wallet.frozen_at.is_some() {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Err(PointsError::WalletFrozen); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
    if wallet.available_balance < amount {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Err(PointsError::InsufficientBalance); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let batches: Vec<BatchRow> = db::table("point_batches") // Do this step, meaning we do this step next
        .filter(col("wallet_id").eq(wallet_id)) // Do this step, meaning we do this step next
        .filter(col("remaining_amount").gt(0)) // Do this step, meaning we do this step next
        .select(["id", "remaining_amount"]) // Do this step, meaning we do this step next
        .order_by("expires_at") // Do this step, meaning we do this step next
        .order_by("id") // Do this step, meaning we do this step next
        .lock_for_update() // Put our hand on the piggy bank so nobody else touches it, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let mut remaining_to_deduct = amount; // Save this info in a labeled sticky note, meaning we do this step next
    for batch in batches {
        // Do this once for every item in the list, meaning we do this step next
        if remaining_to_deduct <= 0 {
            // Ask a yes/no question before moving on, meaning we do this step next
            break; // Do this step, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
        let deduct = remaining_to_deduct.min(batch.remaining_amount); // Save this info in a labeled sticky note, meaning we do this step next
        let new_remaining = batch.remaining_amount - deduct; // Save this info in a labeled sticky note, meaning we do this step next
        db::table("point_batches") // Do this step, meaning we do this step next
            .filter(col("id").eq(batch.id)) // Do this step, meaning we do this step next
            .update(values! { "remaining_amount": new_remaining }) // Do this step, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next
        remaining_to_deduct -= deduct; // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let balance_before = wallet.available_balance; // Save this info in a labeled sticky note, meaning we do this step next
    let balance_after = balance_before - amount; // Save this info in a labeled sticky note, meaning we do this step next

    db::table("wallets") // Do this step, meaning we do this step next
        .filter(col("id").eq(wallet_id)) // Do this step, meaning we do this step next
        .update(values! { "available_balance": balance_after }) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let event_id = format!("redeem:{idempotency_key}"); // Save this info in a labeled sticky note, meaning we do this step next
    db::table("point_ledger") // Do this step, meaning we do this step next
        .insert(
            values! { // Write a brand-new line in the notebook, meaning we do this step next
                "wallet_id": wallet_id, // Do this step, meaning we do this step next
                "entry_type": EntryType::Spent.as_str(), // Do this step, meaning we do this step next
                "amount": -amount, // Do this step, meaning we do this step next
                "balance_before": balance_before, // Do this step, meaning we do this step next
                "balance_after": balance_after, // Do this step, meaning we do this step next
                "event_id": event_id.as_str(), // Do this step, meaning we do this step next
                "reason": reason, // Do this step, meaning we do this step next
            },
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let redemption_id = db::table("redemptions") // Do this step, meaning we do this step next
        .insert_get_id(
            // Write a brand-new line in the notebook, meaning we do this step next
            values! { // Do this step, meaning we do this step next
                "user_id": user_id, // Do this step, meaning we do this step next
                "wallet_id": wallet_id, // Do this step, meaning we do this step next
                "episode_id": episode_id, // Do this step, meaning we do this step next
                "idempotency_key": idempotency_key, // Do this step, meaning we do this step next
                "points_spent": amount, // Do this step, meaning we do this step next
                "status": "completed", // Do this step, meaning we do this step next
            }, // Close the box for this step, meaning we do this step next
            "id", // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    db::table("episode_unlocks") // Do this step, meaning we do this step next
        .insert(
            values! { // Write a brand-new line in the notebook, meaning we do this step next
                "user_id": user_id, // Do this step, meaning we do this step next
                "episode_id": episode_id, // Do this step, meaning we do this step next
                "redemption_id": redemption_id as i64, // Do this step, meaning we do this step next
            },
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(RedemptionResult {
        // Do this step, meaning we do this step next
        redemption_id: redemption_id as i64, // Do this step, meaning we do this step next
        episode_id,                          // Do this step, meaning we do this step next
        points_spent: amount,                // Do this step, meaning we do this step next
        balance_after,                       // Do this step, meaning we do this step next
        status: "completed".to_string(),     // Do this step, meaning we do this step next
    }) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `reverse_points`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn reverse_points(
    // Create a helper that can wait for slow tasks, meaning we do this step next
    wallet_id: i64,                 // Do this step, meaning we do this step next
    amount: i64,                    // Do this step, meaning we do this step next
    event_id: &str,                 // Do this step, meaning we do this step next
    reason: &str,                   // Do this step, meaning we do this step next
    related_ledger_id: Option<i64>, // Do this step, meaning we do this step next
) -> Result<i64, PointsError> {
    // Do this step, meaning we do this step next
    if let Some(ledger_id) = db::table("point_ledger") // Do this step, meaning we do this step next
        .filter(col("event_id").eq(event_id)) // Do this step, meaning we do this step next
        .select(["id"]) // Do this step, meaning we do this step next
        .first::<i64>() // Do this step, meaning we do this step next
        .await?
    // Wait patiently until the task finishes, meaning we do this step next
    {
        // Open the box for this step, meaning we do this step next
        return Ok(ledger_id); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let balance_before: i64 = db::table("wallets") // Do this step, meaning we do this step next
        .filter(col("id").eq(wallet_id)) // Do this step, meaning we do this step next
        .select(["available_balance"]) // Do this step, meaning we do this step next
        .lock_for_update() // Put our hand on the piggy bank so nobody else touches it, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await? // Wait patiently until the task finishes, meaning we do this step next
        .ok_or(PointsError::WalletNotFound)?; // Do this step, meaning we do this step next

    let balance_after = balance_before - amount; // Save this info in a labeled sticky note, meaning we do this step next

    db::table("wallets") // Do this step, meaning we do this step next
        .filter(col("id").eq(wallet_id)) // Do this step, meaning we do this step next
        .update(values! { "available_balance": balance_after }) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let ledger_id = db::table("point_ledger") // Do this step, meaning we do this step next
        .insert_get_id(
            // Write a brand-new line in the notebook, meaning we do this step next
            values! { // Do this step, meaning we do this step next
                "wallet_id": wallet_id, // Do this step, meaning we do this step next
                "entry_type": EntryType::Reversed.as_str(), // Do this step, meaning we do this step next
                "amount": -amount, // Do this step, meaning we do this step next
                "balance_before": balance_before, // Do this step, meaning we do this step next
                "balance_after": balance_after, // Do this step, meaning we do this step next
                "event_id": event_id, // Do this step, meaning we do this step next
                "reason": reason, // Do this step, meaning we do this step next
                "related_ledger_id": related_ledger_id, // Do this step, meaning we do this step next
            }, // Close the box for this step, meaning we do this step next
            "id", // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(ledger_id as i64) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

pub async fn admin_adjust_points(
    wallet_id: i64,
    amount: i64,
    event_id: &str,
    reason: &str,
) -> Result<i64, PointsError> {
    if amount == 0 {
        return Ok(0);
    }

    if let Some(ledger_id) = db::table("point_ledger")
        .filter(col("event_id").eq(event_id))
        .select(["id"])
        .first::<i64>()
        .await?
    {
        return Ok(ledger_id);
    }

    let wallet: WalletLockRow = db::table("wallets")
        .filter(col("id").eq(wallet_id))
        .select(["available_balance", "frozen_at"])
        .lock_for_update()
        .first()
        .await?
        .ok_or(PointsError::WalletNotFound)?;

    let balance_before = wallet.available_balance;
    let balance_after = (balance_before + amount).max(0);
    let actual_delta = balance_after - balance_before;

    let batch_id = if actual_delta > 0 {
        let expires_at = laravel::time::Timestamp::now() + std::time::Duration::from_secs(90 * 86400);
        let id = db::table("point_batches")
            .insert_get_id(
                values! {
                    "wallet_id": wallet_id,
                    "rule_id": Option::<i64>::None,
                    "initial_amount": actual_delta,
                    "remaining_amount": actual_delta,
                    "source_type": "admin_adjustment",
                    "expirable": false,
                    "expires_at": expires_at,
                },
                "id",
            )
            .await?;
        Some(id as i64)
    } else {
        let mut to_deduct = -actual_delta;
        let batches: Vec<BatchRow> = db::table("point_batches")
            .filter(col("wallet_id").eq(wallet_id))
            .filter(col("remaining_amount").gt(0))
            .select(["id", "remaining_amount"])
            .order_by("expires_at")
            .order_by("id")
            .lock_for_update()
            .get()
            .await?;
        for batch in batches {
            if to_deduct <= 0 {
                break;
            }
            let take = batch.remaining_amount.min(to_deduct);
            db::table("point_batches")
                .filter(col("id").eq(batch.id))
                .update(values! { "remaining_amount": batch.remaining_amount - take })
                .await?;
            to_deduct -= take;
        }
        None
    };

    db::table("wallets")
        .filter(col("id").eq(wallet_id))
        .update(values! { "available_balance": balance_after })
        .await?;

    let ledger_id = db::table("point_ledger")
        .insert_get_id(
            values! {
                "wallet_id": wallet_id,
                "entry_type": EntryType::Adjusted.as_str(),
                "amount": actual_delta,
                "balance_before": balance_before,
                "balance_after": balance_after,
                "event_id": event_id,
                "reason": reason,
                "rule_id": Option::<i64>::None,
                "batch_id": batch_id,
                "created_at": laravel::time::Timestamp::now(),
            },
            "id",
        )
        .await?;

    Ok(ledger_id as i64)
}
