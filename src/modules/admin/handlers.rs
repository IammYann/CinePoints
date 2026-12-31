use laravel::db::{self, col, values}; // Grab the tools we need from the toolbox, meaning we do this step next
use laravel::prelude::*; // Grab the tools we need from the toolbox, meaning we do this step next
use serde_json::json; // Grab the tools we need from the toolbox, meaning we do this step next

use crate::modules::points::service::credit_points; // Grab the tools we need from the toolbox, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `UpdateRuleInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct UpdateRuleInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub config_json: serde_json::Value, // Make this visible outside this file, meaning we do this step next
    pub is_active: bool,                // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `AdjustmentInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct AdjustmentInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub wallet_id: i64, // Make this visible outside this file, meaning we do this step next
    pub amount: i64,    // Make this visible outside this file, meaning we do this step next
    pub reason: String, // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `EpisodeInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct EpisodeInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub title: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub video_url: String,     // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `CreateDramaInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct CreateDramaInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub title: String, // Make this visible outside this file, meaning we do this step next
    pub slug: String,  // Make this visible outside this file, meaning we do this step next
    pub description: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub thumbnail_url: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub movie_url: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub episodes: Option<Vec<EpisodeInput>>, // Make this visible outside this file, meaning we do this step next
    pub is_premium: Option<bool>, // Make this visible outside this file, meaning we do this step next
    pub unlock_cost_points: Option<i64>, // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `UpdateDramaInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct UpdateDramaInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub title: String, // Make this visible outside this file, meaning we do this step next
    pub description: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub thumbnail_url: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub movie_url: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub is_premium: Option<bool>, // Make this visible outside this file, meaning we do this step next
    pub unlock_cost_points: Option<i64>, // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `AddSeasonInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct AddSeasonInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub title: Option<String>, // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `AddEpisodeInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct AddEpisodeInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub title: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub video_url: String,     // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `UpdateEpisodeInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct UpdateEpisodeInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub title: String,     // Make this visible outside this file, meaning we do this step next
    pub video_url: String, // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

pub async fn require_admin(req: &Request) -> Result<i64, Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = crate::modules::auth::token::require_user_id(req)?;

    let role: Option<String> = db::table("users") // Do this step, meaning we do this step next
        .filter(col("id").eq(user_id)) // Do this step, meaning we do this step next
        .select(["role"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await // Wait patiently until the task finishes, meaning we do this step next
        .ok() // Do this step, meaning we do this step next
        .flatten(); // Do this step, meaning we do this step next

    if role.as_deref() != Some("admin") {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Err(Response::new(laravel::http::Json(json!({ "error": "Admin role required" }))).with_status(403)); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
    Ok(user_id) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `update_rule`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn update_rule(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let admin_id = match require_admin(&req).await {
        // Save this info in a labeled sticky note, meaning we do this step next
        Ok(id) => id,                 // Do this step, meaning we do this step next
        Err(resp) => return Ok(resp), // Do this step, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next
    let code = req.route("code").unwrap_or_default(); // Grab the ID or name from the web address, meaning we do this step next
    let input: UpdateRuleInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    db::table("reward_rules") // Do this step, meaning we do this step next
        .filter(col("code").eq(code)) // Do this step, meaning we do this step next
        .update(
            values! { // Change the saved info in the notebook, meaning we do this step next
                "config_json": input.config_json.to_string(), // Do this step, meaning we do this step next
                "is_active": input.is_active, // Do this step, meaning we do this step next
                "updated_by": admin_id, // Do this step, meaning we do this step next
                "updated_at": laravel::time::Timestamp::now(), // Do this step, meaning we do this step next
            },
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    db::table("audit_logs") // Do this step, meaning we do this step next
        .insert(
            values! { // Write a brand-new line in the notebook, meaning we do this step next
                "actor_id": admin_id, // Do this step, meaning we do this step next
                "action": "update_rule", // Do this step, meaning we do this step next
                "target_type": "reward_rule", // Do this step, meaning we do this step next
                "target_id": 0_i64, // Do this step, meaning we do this step next
                "after_json": input.config_json.to_string(), // Do this step, meaning we do this step next
            },
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ "updated": true, "code": code }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `request_adjustment`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn request_adjustment(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let admin_id = match require_admin(&req).await {
        // Save this info in a labeled sticky note, meaning we do this step next
        Ok(id) => id,                 // Do this step, meaning we do this step next
        Err(resp) => return Ok(resp), // Do this step, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next
    let input: AdjustmentInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next
    let needs_second_approver = input.amount.abs() > 1000; // Save this info in a labeled sticky note, meaning we do this step next

    let adj_id = db::table("admin_adjustments") // Do this step, meaning we do this step next
        .insert_get_id(
            // Write a brand-new line in the notebook, meaning we do this step next
            values! { // Do this step, meaning we do this step next
                "wallet_id": input.wallet_id, // Do this step, meaning we do this step next
                "amount": input.amount, // Do this step, meaning we do this step next
                "reason": input.reason.as_str(), // Do this step, meaning we do this step next
                "requested_by": admin_id, // Do this step, meaning we do this step next
                "status": if needs_second_approver { "pending_approval" } else { "applied" }, // Do this step, meaning we do this step next
            }, // Close the box for this step, meaning we do this step next
            "id", // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await? as i64; // Wait patiently until the task finishes, meaning we do this step next

    if !needs_second_approver {
        // Ask a yes/no question before moving on, meaning we do this step next
        let event_id = format!("admin_adj:{adj_id}"); // Save this info in a labeled sticky note, meaning we do this step next
        db::transaction(async |_| {
            // Do this step, meaning we do this step next
            crate::modules::points::service::admin_adjust_points(
                // Do this step, meaning we do this step next
                input.wallet_id, // Do this step, meaning we do this step next
                input.amount,    // Do this step, meaning we do this step next
                &event_id,       // Do this step, meaning we do this step next
                &input.reason,   // Do this step, meaning we do this step next
            ) // Do this step, meaning we do this step next
            .await // Wait patiently until the task finishes, meaning we do this step next
            .map_err(|e| laravel::Error::msg(e.to_string())) // Do this step, meaning we do this step next
        }) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ // Send the final answer back to the screen, meaning we do this step next
            "adjustment_id": adj_id, // Do this step, meaning we do this step next
            "requires_second_approver": needs_second_approver, // Do this step, meaning we do this step next
        }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `list_users`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn list_users(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = require_admin(&req).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(resp); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
    #[derive(db::FromRow, serde::Serialize)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `UserRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct UserRow {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        id: i64,        // Do this step, meaning we do this step next
        name: String,   // Do this step, meaning we do this step next
        email: String,  // Do this step, meaning we do this step next
        role: String,   // Do this step, meaning we do this step next
        status: String, // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    #[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `WalletBal` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct WalletBal {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        user_id: i64,           // Do this step, meaning we do this step next
        available_balance: i64, // Do this step, meaning we do this step next
        pending_balance: i64,   // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let users: Vec<UserRow> = db::table("users") // Do this step, meaning we do this step next
        .select(["id", "name", "email", "role", "status"]) // Do this step, meaning we do this step next
        .order_by("id") // Do this step, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let wallets: Vec<WalletBal> = db::table("wallets") // Do this step, meaning we do this step next
        .select(["user_id", "available_balance", "pending_balance"]) // Do this step, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let items: Vec<serde_json::Value> = users // Save this info in a labeled sticky note, meaning we do this step next
        .into_iter() // Do this step, meaning we do this step next
        .map(|u| {
            // Do this step, meaning we do this step next
            let w = wallets.iter().find(|w| w.user_id == u.id); // Save this info in a labeled sticky note, meaning we do this step next
            json!({ // Do this step, meaning we do this step next
                "id": u.id, // Do this step, meaning we do this step next
                "name": u.name, // Do this step, meaning we do this step next
                "email": u.email, // Do this step, meaning we do this step next
                "role": u.role, // Do this step, meaning we do this step next
                "status": u.status, // Do this step, meaning we do this step next
                "available_balance": w.map(|x| x.available_balance).unwrap_or(0), // Do this step, meaning we do this step next
                "pending_balance": w.map(|x| x.pending_balance).unwrap_or(0), // Do this step, meaning we do this step next
            }) // Do this step, meaning we do this step next
        }) // Do this step, meaning we do this step next
        .collect(); // Do this step, meaning we do this step next

    Ok(Response::new(laravel::http::Json(json!({ "users": items })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `promote_user`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn promote_user(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let admin_id = match require_admin(&req).await {
        // Save this info in a labeled sticky note, meaning we do this step next
        Ok(id) => id,                 // Do this step, meaning we do this step next
        Err(resp) => return Ok(resp), // Do this step, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next
    let user_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next
    if user_id == admin_id {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "error": "Cannot demote yourself" }))).with_status(400)); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    db::table("users") // Do this step, meaning we do this step next
        .filter(col("id").eq(user_id)) // Do this step, meaning we do this step next
        .update(values! { "role": "admin" }) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    db::table("audit_logs") // Do this step, meaning we do this step next
        .insert(
            values! { // Write a brand-new line in the notebook, meaning we do this step next
                "actor_id": admin_id, // Do this step, meaning we do this step next
                "action": "promote_to_admin", // Do this step, meaning we do this step next
                "target_type": "user", // Do this step, meaning we do this step next
                "target_id": user_id, // Do this step, meaning we do this step next
            },
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ "promoted": true, "user_id": user_id }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `user_history`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn user_history(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = require_admin(&req).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(resp); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
    let user_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next

    let Some(wallet_id) = db::table("wallets") // Do this step, meaning we do this step next
        .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
        .select(["id"]) // Do this step, meaning we do this step next
        .first::<i64>() // Do this step, meaning we do this step next
        .await?
    // Wait patiently until the task finishes, meaning we do this step next
    else {
        // Otherwise, do this instead, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "history": [] })))); // Stop here and send this answer back right away, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    #[derive(db::FromRow, serde::Serialize)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `Row` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct Row {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        id: i64,                                      // Do this step, meaning we do this step next
        entry_type: String,                           // Do this step, meaning we do this step next
        amount: i64,                                  // Do this step, meaning we do this step next
        balance_before: i64,                          // Do this step, meaning we do this step next
        balance_after: i64,                           // Do this step, meaning we do this step next
        reason: String,                               // Do this step, meaning we do this step next
        created_at: Option<laravel::time::Timestamp>, // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let history: Vec<Row> = db::table("point_ledger") // Do this step, meaning we do this step next
        .filter(col("wallet_id").eq(wallet_id)) // Do this step, meaning we do this step next
        .select([
            "id",
            "entry_type",
            "amount",
            "balance_before",
            "balance_after",
            "reason",
            "created_at",
        ]) // Do this step, meaning we do this step next
        .order_by("id") // Do this step, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(json!({ "history": history })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `list_rules`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn list_rules(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = require_admin(&req).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(resp); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
    #[derive(db::FromRow, serde::Serialize)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `RuleRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct RuleRow {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        id: i64,             // Do this step, meaning we do this step next
        code: String,        // Do this step, meaning we do this step next
        name: String,        // Do this step, meaning we do this step next
        config_json: String, // Do this step, meaning we do this step next
        is_active: bool,     // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let rules: Vec<RuleRow> = db::table("reward_rules") // Do this step, meaning we do this step next
        .select(["id", "code", "name", "config_json", "is_active"]) // Do this step, meaning we do this step next
        .order_by("id") // Do this step, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(json!({ "rules": rules })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `create_drama`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn create_drama(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = require_admin(&req).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(resp); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
    let input: CreateDramaInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    let is_premium = input.is_premium.unwrap_or(false); // Save this info in a labeled sticky note, meaning we do this step next
    let unlock_cost = input.unlock_cost_points.unwrap_or(60).max(0); // Save this info in a labeled sticky note, meaning we do this step next

    let res = db::table("dramas") // Do this step, meaning we do this step next
        .insert_get_id(
            // Write a brand-new line in the notebook, meaning we do this step next
            values! { // Do this step, meaning we do this step next
                "title": input.title.as_str(), // Do this step, meaning we do this step next
                "slug": input.slug.as_str(), // Do this step, meaning we do this step next
                "description": input.description.as_deref(), // Do this step, meaning we do this step next
                "thumbnail_url": input.thumbnail_url.as_deref(), // Do this step, meaning we do this step next
                "is_premium": is_premium, // Do this step, meaning we do this step next
                "unlock_cost_points": unlock_cost, // Do this step, meaning we do this step next
                "is_published": true, // Do this step, meaning we do this step next
            }, // Close the box for this step, meaning we do this step next
            "id", // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await; // Wait patiently until the task finishes, meaning we do this step next

    match res {
        // Pick the right path based on what happened, meaning we do this step next
        Ok(id) => {
            // Do this step, meaning we do this step next
            let eps = input.episodes.unwrap_or_default(); // Save this info in a labeled sticky note, meaning we do this step next
            if !eps.is_empty() {
                // Ask a yes/no question before moving on, meaning we do this step next
                let season_id = db::table("seasons") // Do this step, meaning we do this step next
                    .insert_get_id(
                        // Write a brand-new line in the notebook, meaning we do this step next
                        values! { // Do this step, meaning we do this step next
                            "drama_id": id as i64, // Do this step, meaning we do this step next
                            "season_number": 1_i32, // Do this step, meaning we do this step next
                            "title": "Season 1", // Do this step, meaning we do this step next
                        }, // Close the box for this step, meaning we do this step next
                        "id", // Do this step, meaning we do this step next
                    ) // Do this step, meaning we do this step next
                    .await?; // Wait patiently until the task finishes, meaning we do this step next
                for (idx, ep) in eps.into_iter().enumerate() {
                    // Do this once for every item in the list, meaning we do this step next
                    let ep_num = (idx + 1) as i32; // Save this info in a labeled sticky note, meaning we do this step next
                    let ep_title = ep
                        .title
                        .filter(|t| !t.is_empty())
                        .unwrap_or_else(|| format!("Episode {ep_num}")); // Save this info in a labeled sticky note, meaning we do this step next
                    db::table("episodes") // Do this step, meaning we do this step next
                        .insert(
                            values! { // Write a brand-new line in the notebook, meaning we do this step next
                                "season_id": season_id as i64, // Do this step, meaning we do this step next
                                "episode_number": ep_num, // Do this step, meaning we do this step next
                                "title": ep_title.as_str(), // Do this step, meaning we do this step next
                                "hls_manifest_key": ep.video_url.as_str(), // Do this step, meaning we do this step next
                                "thumbnail_url": input.thumbnail_url.as_deref(), // Do this step, meaning we do this step next
                                "is_published": true, // Do this step, meaning we do this step next
                            },
                        ) // Do this step, meaning we do this step next
                        .await?; // Wait patiently until the task finishes, meaning we do this step next
                } // Close the box for this step, meaning we do this step next
            } else if let Some(movie_url) = input.movie_url.filter(|u| !u.is_empty()) {
                // Only look at rows that match this rule, meaning we do this step next
                let season_id = db::table("seasons") // Do this step, meaning we do this step next
                    .insert_get_id(
                        // Write a brand-new line in the notebook, meaning we do this step next
                        values! { // Do this step, meaning we do this step next
                            "drama_id": id as i64, // Do this step, meaning we do this step next
                            "season_number": 1_i32, // Do this step, meaning we do this step next
                            "title": "Season 1", // Do this step, meaning we do this step next
                        }, // Close the box for this step, meaning we do this step next
                        "id", // Do this step, meaning we do this step next
                    ) // Do this step, meaning we do this step next
                    .await?; // Wait patiently until the task finishes, meaning we do this step next
                db::table("episodes") // Do this step, meaning we do this step next
                    .insert(
                        values! { // Write a brand-new line in the notebook, meaning we do this step next
                            "season_id": season_id as i64, // Do this step, meaning we do this step next
                            "episode_number": 1_i32, // Do this step, meaning we do this step next
                            "title": input.title.as_str(), // Do this step, meaning we do this step next
                            "hls_manifest_key": movie_url.as_str(), // Do this step, meaning we do this step next
                            "thumbnail_url": input.thumbnail_url.as_deref(), // Do this step, meaning we do this step next
                            "is_published": true, // Do this step, meaning we do this step next
                        },
                    ) // Do this step, meaning we do this step next
                    .await?; // Wait patiently until the task finishes, meaning we do this step next
            } // Close the box for this step, meaning we do this step next
            Ok(Response::new(laravel::http::Json(json!({ "id": id, "slug": input.slug }))).with_status(201)) // Do this step, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
        Err(e) => Ok(Response::new(laravel::http::Json(json!({ "error": e.to_string() }))).with_status(400)), // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `list_dramas`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn list_dramas(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = require_admin(&req).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(resp); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    #[derive(db::FromRow, serde::Serialize)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `DramaRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct DramaRow {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        id: i64,                       // Do this step, meaning we do this step next
        title: String,                 // Do this step, meaning we do this step next
        slug: String,                  // Do this step, meaning we do this step next
        description: Option<String>,   // Do this step, meaning we do this step next
        thumbnail_url: Option<String>, // Do this step, meaning we do this step next
        is_premium: bool,              // Do this step, meaning we do this step next
        unlock_cost_points: i64,       // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let dramas: Vec<DramaRow> = db::table("dramas") // Do this step, meaning we do this step next
        .select([
            "id",
            "title",
            "slug",
            "description",
            "thumbnail_url",
            "is_premium",
            "unlock_cost_points",
        ]) // Do this step, meaning we do this step next
        .order_by("id") // Do this step, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let mut result = Vec::with_capacity(dramas.len()); // Save this info in a labeled sticky note, meaning we do this step next
    for d in dramas {
        // Do this once for every item in the list, meaning we do this step next
        let season_ids: Vec<i64> = db::table("seasons") // Do this step, meaning we do this step next
            .filter(col("drama_id").eq(d.id)) // Do this step, meaning we do this step next
            .select(["id"]) // Do this step, meaning we do this step next
            .get() // Grab every matching row in a list, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next
        let mut ep_count = 0_u64; // Save this info in a labeled sticky note, meaning we do this step next
        for sid in &season_ids {
            // Do this once for every item in the list, meaning we do this step next
            ep_count += db::table("episodes") // Do this step, meaning we do this step next
                .filter(col("season_id").eq(*sid)) // Do this step, meaning we do this step next
                .count() // Count how many rows match, meaning we do this step next
                .await?; // Wait patiently until the task finishes, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
        let content_type = if season_ids.len() > 1 || ep_count > 1 {
            // Save this info in a labeled sticky note, meaning we do this step next
            "series" // Do this step, meaning we do this step next
        } else {
            // Do this step, meaning we do this step next
            "show" // Do this step, meaning we do this step next
        }; // Close the box for this step, meaning we do this step next
        result.push(json!({ // Do this step, meaning we do this step next
            "id": d.id, // Do this step, meaning we do this step next
            "title": d.title, // Do this step, meaning we do this step next
            "slug": d.slug, // Do this step, meaning we do this step next
            "description": d.description, // Do this step, meaning we do this step next
            "thumbnail_url": d.thumbnail_url, // Do this step, meaning we do this step next
            "is_premium": d.is_premium, // Do this step, meaning we do this step next
            "unlock_cost_points": d.unlock_cost_points, // Do this step, meaning we do this step next
            "content_type": content_type, // Do this step, meaning we do this step next
        })); // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    Ok(Response::new(laravel::http::Json(json!({ "dramas": result })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `update_drama`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn update_drama(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = require_admin(&req).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(resp); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let drama_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next
    let input: UpdateDramaInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    let is_premium = input.is_premium.unwrap_or(false); // Save this info in a labeled sticky note, meaning we do this step next
    let unlock_cost = input.unlock_cost_points.unwrap_or(60).max(0); // Save this info in a labeled sticky note, meaning we do this step next

    db::table("dramas") // Do this step, meaning we do this step next
        .filter(col("id").eq(drama_id)) // Do this step, meaning we do this step next
        .update(
            values! { // Change the saved info in the notebook, meaning we do this step next
                "title": input.title.as_str(), // Do this step, meaning we do this step next
                "description": input.description.as_deref(), // Do this step, meaning we do this step next
                "thumbnail_url": input.thumbnail_url.as_deref(), // Do this step, meaning we do this step next
                "is_premium": is_premium, // Do this step, meaning we do this step next
                "unlock_cost_points": unlock_cost, // Do this step, meaning we do this step next
            },
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    if let Some(movie_url) = input.movie_url.filter(|u| !u.is_empty()) {
        // Only look at rows that match this rule, meaning we do this step next
        if let Some(season_id) = db::table("seasons") // Do this step, meaning we do this step next
            .filter(col("drama_id").eq(drama_id)) // Do this step, meaning we do this step next
            .select(["id"]) // Do this step, meaning we do this step next
            .first::<i64>() // Do this step, meaning we do this step next
            .await?
        // Wait patiently until the task finishes, meaning we do this step next
        {
            // Open the box for this step, meaning we do this step next
            db::table("episodes") // Do this step, meaning we do this step next
                .filter(col("season_id").eq(season_id)) // Do this step, meaning we do this step next
                .update(values! { "hls_manifest_key": movie_url.as_str() }) // Do this step, meaning we do this step next
                .await?; // Wait patiently until the task finishes, meaning we do this step next
        } else {
            // Do this step, meaning we do this step next
            let season_id = db::table("seasons") // Do this step, meaning we do this step next
                .insert_get_id(
                    // Write a brand-new line in the notebook, meaning we do this step next
                    values! { // Do this step, meaning we do this step next
                        "drama_id": drama_id, // Do this step, meaning we do this step next
                        "season_number": 1_i32, // Do this step, meaning we do this step next
                        "title": "Season 1", // Do this step, meaning we do this step next
                    }, // Close the box for this step, meaning we do this step next
                    "id", // Do this step, meaning we do this step next
                ) // Do this step, meaning we do this step next
                .await?; // Wait patiently until the task finishes, meaning we do this step next
            db::table("episodes") // Do this step, meaning we do this step next
                .insert(
                    values! { // Write a brand-new line in the notebook, meaning we do this step next
                        "season_id": season_id as i64, // Do this step, meaning we do this step next
                        "episode_number": 1_i32, // Do this step, meaning we do this step next
                        "title": input.title.as_str(), // Do this step, meaning we do this step next
                        "hls_manifest_key": movie_url.as_str(), // Do this step, meaning we do this step next
                        "thumbnail_url": input.thumbnail_url.as_deref(), // Do this step, meaning we do this step next
                        "is_published": true, // Do this step, meaning we do this step next
                    },
                ) // Do this step, meaning we do this step next
                .await?; // Wait patiently until the task finishes, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ "updated": true, "id": drama_id }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `demote_user`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn demote_user(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let admin_id = match require_admin(&req).await {
        // Save this info in a labeled sticky note, meaning we do this step next
        Ok(id) => id,                 // Do this step, meaning we do this step next
        Err(resp) => return Ok(resp), // Do this step, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next
    let user_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next
    if user_id == admin_id {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "error": "Cannot demote yourself" }))).with_status(400)); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    db::table("users") // Do this step, meaning we do this step next
        .filter(col("id").eq(user_id)) // Do this step, meaning we do this step next
        .update(values! { "role": "user" }) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    db::table("audit_logs") // Do this step, meaning we do this step next
        .insert(
            values! { // Write a brand-new line in the notebook, meaning we do this step next
                "actor_id": admin_id, // Do this step, meaning we do this step next
                "action": "demote_from_admin", // Do this step, meaning we do this step next
                "target_type": "user", // Do this step, meaning we do this step next
                "target_id": user_id, // Do this step, meaning we do this step next
            },
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ "demoted": true, "user_id": user_id }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `add_season`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn add_season(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = require_admin(&req).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(resp); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let drama_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next
    let input: AddSeasonInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    let existing_count = db::table("seasons") // Do this step, meaning we do this step next
        .filter(col("drama_id").eq(drama_id)) // Do this step, meaning we do this step next
        .count() // Count how many rows match, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next
    let next_num = (existing_count + 1) as i32; // Save this info in a labeled sticky note, meaning we do this step next
    let title = input // Save this info in a labeled sticky note, meaning we do this step next
        .title // Do this step, meaning we do this step next
        .filter(|t| !t.is_empty()) // Only look at rows that match this rule, meaning we do this step next
        .unwrap_or_else(|| format!("Season {next_num}")); // Do this step, meaning we do this step next

    let id = db::table("seasons") // Do this step, meaning we do this step next
        .insert_get_id(
            // Write a brand-new line in the notebook, meaning we do this step next
            values! { // Do this step, meaning we do this step next
                "drama_id": drama_id, // Do this step, meaning we do this step next
                "season_number": next_num, // Do this step, meaning we do this step next
                "title": title.as_str(), // Do this step, meaning we do this step next
            }, // Close the box for this step, meaning we do this step next
            "id", // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ // Send the final answer back to the screen, meaning we do this step next
            "id": id, // Do this step, meaning we do this step next
            "season_number": next_num, // Do this step, meaning we do this step next
            "title": title, // Do this step, meaning we do this step next
        }),
    )) // Do this step, meaning we do this step next
    .with_status(201)) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `add_episode`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn add_episode(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = require_admin(&req).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(resp); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let season_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next
    let input: AddEpisodeInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    let existing_count = db::table("episodes") // Do this step, meaning we do this step next
        .filter(col("season_id").eq(season_id)) // Do this step, meaning we do this step next
        .count() // Count how many rows match, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next
    let next_num = (existing_count + 1) as i32; // Save this info in a labeled sticky note, meaning we do this step next
    let title = input // Save this info in a labeled sticky note, meaning we do this step next
        .title // Do this step, meaning we do this step next
        .filter(|t| !t.is_empty()) // Only look at rows that match this rule, meaning we do this step next
        .unwrap_or_else(|| format!("Episode {next_num}")); // Do this step, meaning we do this step next

    let id = db::table("episodes") // Do this step, meaning we do this step next
        .insert_get_id(
            // Write a brand-new line in the notebook, meaning we do this step next
            values! { // Do this step, meaning we do this step next
                "season_id": season_id, // Do this step, meaning we do this step next
                "episode_number": next_num, // Do this step, meaning we do this step next
                "title": title.as_str(), // Do this step, meaning we do this step next
                "hls_manifest_key": input.video_url.as_str(), // Do this step, meaning we do this step next
                "is_published": true, // Do this step, meaning we do this step next
            }, // Close the box for this step, meaning we do this step next
            "id", // Do this step, meaning we do this step next
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ // Send the final answer back to the screen, meaning we do this step next
            "id": id, // Do this step, meaning we do this step next
            "episode_number": next_num, // Do this step, meaning we do this step next
            "title": title, // Do this step, meaning we do this step next
        }),
    )) // Do this step, meaning we do this step next
    .with_status(201)) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `update_episode`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn update_episode(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = require_admin(&req).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(resp); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let episode_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next
    let input: UpdateEpisodeInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    db::table("episodes") // Do this step, meaning we do this step next
        .filter(col("id").eq(episode_id)) // Do this step, meaning we do this step next
        .update(
            values! { // Change the saved info in the notebook, meaning we do this step next
                "title": input.title.as_str(), // Do this step, meaning we do this step next
                "hls_manifest_key": input.video_url.as_str(), // Do this step, meaning we do this step next
            },
        ) // Do this step, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ "updated": true, "id": episode_id }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `delete_episode`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn delete_episode(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = require_admin(&req).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(resp); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let episode_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next
    let season_id: Option<i64> = db::table("episodes") // Do this step, meaning we do this step next
        .filter(col("id").eq(episode_id)) // Do this step, meaning we do this step next
        .select(["season_id"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    db::table("episodes") // Do this step, meaning we do this step next
        .filter(col("id").eq(episode_id)) // Do this step, meaning we do this step next
        .delete() // Erase this line from the notebook, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let mut season_removed = false; // Save this info in a labeled sticky note, meaning we do this step next
    if let Some(sid) = season_id {
        // Ask a yes/no question before moving on, meaning we do this step next
        let remaining = db::table("episodes") // Do this step, meaning we do this step next
            .filter(col("season_id").eq(sid)) // Do this step, meaning we do this step next
            .count() // Count how many rows match, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next
        if remaining == 0 {
            // Ask a yes/no question before moving on, meaning we do this step next
            db::table("seasons").filter(col("id").eq(sid)).delete().await?; // Only look at rows that match this rule, meaning we do this step next
            season_removed = true; // Do this step, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ // Send the final answer back to the screen, meaning we do this step next
            "deleted": true, // Do this step, meaning we do this step next
            "season_removed": season_removed, // Do this step, meaning we do this step next
        }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `delete_season`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn delete_season(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    if let Err(resp) = require_admin(&req).await {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(resp); // Stop here and send this answer back right away, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let season_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next
    let ep_count = db::table("episodes") // Do this step, meaning we do this step next
        .filter(col("season_id").eq(season_id)) // Do this step, meaning we do this step next
        .count() // Count how many rows match, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    if ep_count > 0 {
        // Ask a yes/no question before moving on, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(
            json!({ // Stop here and send this answer back right away, meaning we do this step next
                "error": "Cannot delete season that still has episodes" // Do this step, meaning we do this step next
            }),
        )) // Do this step, meaning we do this step next
        .with_status(400)); // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    db::table("seasons") // Do this step, meaning we do this step next
        .filter(col("id").eq(season_id)) // Do this step, meaning we do this step next
        .delete() // Erase this line from the notebook, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ "deleted": true, "id": season_id }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next
