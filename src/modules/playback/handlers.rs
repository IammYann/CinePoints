use laravel::db::{self, col, values}; // Grab the tools we need from the toolbox, meaning we do this step next
use laravel::prelude::*; // Grab the tools we need from the toolbox, meaning we do this step next
use serde_json::json; // Grab the tools we need from the toolbox, meaning we do this step next

use crate::modules::points::service::credit_points; // Grab the tools we need from the toolbox, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `ProgressInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct ProgressInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub position_seconds: i32, // Make this visible outside this file, meaning we do this step next
    pub played_seconds: i32,   // Make this visible outside this file, meaning we do this step next
    pub autoplay_count: Option<i32>, // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(db::FromRow)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `EpisodeRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
struct EpisodeRow {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    id: i64,                  // Do this step, meaning we do this step next
    season_id: i64,           // Do this step, meaning we do this step next
    duration_seconds: i32,    // Do this step, meaning we do this step next
    hls_manifest_key: String, // Do this step, meaning we do this step next
    is_premium: bool,         // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `playback_url`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn playback_url(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };
    let episode_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next

    let episode: Option<EpisodeRow> = db::table("episodes") // Do this step, meaning we do this step next
        .filter(col("id").eq(episode_id)) // Do this step, meaning we do this step next
        .select(["id", "season_id", "duration_seconds", "hls_manifest_key", "is_premium"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let Some(ep) = episode else {
        // Save this info in a labeled sticky note, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "error": "episode not found" }))).with_status(404)); // Stop here and send this answer back right away, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    let drama_id: Option<i64> = db::table("seasons")
        .filter(col("id").eq(ep.season_id))
        .select(["drama_id"])
        .first()
        .await?;
    let drama_is_premium: bool = if let Some(did) = drama_id {
        db::table("dramas")
            .filter(col("id").eq(did))
            .select(["is_premium"])
            .first::<bool>()
            .await?
            .unwrap_or(false)
    } else {
        false
    };

    if ep.is_premium || drama_is_premium {
        // Ask a yes/no question before moving on, meaning we do this step next
        let unlocked = db::table("episode_unlocks") // Do this step, meaning we do this step next
            .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
            .filter(col("episode_id").eq(episode_id)) // Do this step, meaning we do this step next
            .select(["id"]) // Do this step, meaning we do this step next
            .first::<i64>() // Do this step, meaning we do this step next
            .await? // Wait patiently until the task finishes, meaning we do this step next
            .is_some(); // Do this step, meaning we do this step next

        if !unlocked {
            // Ask a yes/no question before moving on, meaning we do this step next
            return Ok(Response::new(laravel::http::Json(json!({ "error": "episode is locked" }))).with_status(403)); // Stop here and send this answer back right away, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let now_ts = laravel::time::Timestamp::now().as_second();
    let start_key = format!("playback_start:{user_id}:{episode_id}");
    let _ = laravel::cache::put(&start_key, &now_ts, std::time::Duration::from_secs(7200)).await;
    let expires = now_ts + 300; // Save this info in a labeled sticky note, meaning we do this step next
    let signed_url = format!(
        // Save this info in a labeled sticky note, meaning we do this step next
        "https://cdn.example.local/hls/{}?exp={expires}&uid={user_id}", // Build signed HLS URL
        ep.hls_manifest_key                                             // Do this step, meaning we do this step next
    ); // Close the box for this step, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ // Send the final answer back to the screen, meaning we do this step next
            "episode_id": ep.id, // Do this step, meaning we do this step next
            "hls_url": signed_url, // Do this step, meaning we do this step next
            "expires_at": expires, // Do this step, meaning we do this step next
        }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `update_progress`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn update_progress(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };
    let episode_id: i64 = req.route("id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next
    let input: ProgressInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    let episode: Option<EpisodeRow> = db::table("episodes") // Do this step, meaning we do this step next
        .filter(col("id").eq(episode_id)) // Do this step, meaning we do this step next
        .select(["id", "season_id", "duration_seconds", "hls_manifest_key", "is_premium"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let Some(ep) = episode else {
        // Save this info in a labeled sticky note, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "error": "episode not found" }))).with_status(404)); // Stop here and send this answer back right away, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    let now_ts = laravel::time::Timestamp::now().as_second();
    let start_key = format!("playback_start:{user_id}:{episode_id}");
    let started_at: Option<i64> = laravel::cache::get(&start_key).await.ok().flatten();
    let elapsed_seconds = match started_at {
        Some(ts) => (now_ts - ts).max(0) + 5,
        None => {
            let _ = laravel::cache::put(&start_key, &now_ts, std::time::Duration::from_secs(7200)).await;
            5
        }
    };
    let effective_played_seconds = (input.played_seconds as i64).min(elapsed_seconds).max(0);

    let duration = ep.duration_seconds.max(30) as f64; // Save this info in a labeled sticky note, meaning we do this step next
    let percent = ((effective_played_seconds as f64 / duration) * 100.0).min(100.0); // Save this info in a labeled sticky note, meaning we do this step next
    let completed = percent >= 80.0; // Save this info in a labeled sticky note, meaning we do this step next

    let existing_progress: Option<i64> = db::table("watch_progress") // Do this step, meaning we do this step next
        .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
        .filter(col("episode_id").eq(episode_id)) // Do this step, meaning we do this step next
        .select(["id"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    if let Some(wp_id) = existing_progress {
        // Ask a yes/no question before moving on, meaning we do this step next
        db::table("watch_progress") // Do this step, meaning we do this step next
            .filter(col("id").eq(wp_id)) // Do this step, meaning we do this step next
            .update(
                values! { // Change the saved info in the notebook, meaning we do this step next
                    "position_seconds": input.position_seconds, // Do this step, meaning we do this step next
                    "played_seconds": input.played_seconds, // Do this step, meaning we do this step next
                    "percent_played": percent, // Do this step, meaning we do this step next
                    "completed": completed, // Do this step, meaning we do this step next
                },
            ) // Do this step, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next
    } else {
        // Do this step, meaning we do this step next
        db::table("watch_progress") // Do this step, meaning we do this step next
            .insert(
                values! { // Write a brand-new line in the notebook, meaning we do this step next
                    "user_id": user_id, // Do this step, meaning we do this step next
                    "episode_id": episode_id, // Do this step, meaning we do this step next
                    "position_seconds": input.position_seconds, // Do this step, meaning we do this step next
                    "played_seconds": input.played_seconds, // Do this step, meaning we do this step next
                    "percent_played": percent, // Do this step, meaning we do this step next
                    "completed": completed, // Do this step, meaning we do this step next
                },
            ) // Do this step, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let mut points_earned = 0_i64; // Save this info in a labeled sticky note, meaning we do this step next
    let autoplay_blocked = input.autoplay_count.unwrap_or(0) > 10; // Save this info in a labeled sticky note, meaning we do this step next

    let drama_id: Option<i64> = db::table("seasons") // Do this step, meaning we do this step next
        .filter(col("id").eq(ep.season_id)) // Do this step, meaning we do this step next
        .select(["drama_id"]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let is_series = if let Some(did) = drama_id {
        // Save this info in a labeled sticky note, meaning we do this step next
        let season_ids: Vec<i64> = db::table("seasons") // Do this step, meaning we do this step next
            .filter(col("drama_id").eq(did)) // Do this step, meaning we do this step next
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
        season_ids.len() > 1 || ep_count > 1 // Do this step, meaning we do this step next
    } else {
        // Do this step, meaning we do this step next
        false // Do this step, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    if completed && !autoplay_blocked && !ep.is_premium {
        // Ask a yes/no question before moving on, meaning we do this step next
        let unlocked_with_points = db::table("episode_unlocks") // Do this step, meaning we do this step next
            .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
            .filter(col("episode_id").eq(episode_id)) // Do this step, meaning we do this step next
            .select(["id"]) // Do this step, meaning we do this step next
            .first::<i64>() // Do this step, meaning we do this step next
            .await? // Wait patiently until the task finishes, meaning we do this step next
            .is_some(); // Do this step, meaning we do this step next

        if !unlocked_with_points {
            // Ask a yes/no question before moving on, meaning we do this step next
            let today_start = format!("{} 00:00:00", laravel::time::Timestamp::now().format("%Y-%m-%d")); // Save this info in a labeled sticky note, meaning we do this step next
            let season_ep_ids: Vec<i64> = db::table("episodes") // Do this step, meaning we do this step next
                .filter(col("season_id").eq(ep.season_id)) // Do this step, meaning we do this step next
                .select(["id"]) // Do this step, meaning we do this step next
                .get() // Grab every matching row in a list, meaning we do this step next
                .await?; // Wait patiently until the task finishes, meaning we do this step next
            let mut completed_in_season = 0_usize; // Save this info in a labeled sticky note, meaning we do this step next
            for sid in &season_ep_ids {
                // Do this once for every item in the list, meaning we do this step next
                let done = db::table("watch_progress") // Do this step, meaning we do this step next
                    .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
                    .filter(col("episode_id").eq(*sid)) // Do this step, meaning we do this step next
                    .filter(col("completed").eq(true)) // Do this step, meaning we do this step next
                    .select(["id"]) // Do this step, meaning we do this step next
                    .first::<i64>() // Do this step, meaning we do this step next
                    .await? // Wait patiently until the task finishes, meaning we do this step next
                    .is_some(); // Do this step, meaning we do this step next
                if done {
                    // Ask a yes/no question before moving on, meaning we do this step next
                    completed_in_season += 1; // Do this step, meaning we do this step next
                } // Close the box for this step, meaning we do this step next
            } // Close the box for this step, meaning we do this step next
            let entire_season_done = !season_ep_ids.is_empty() && completed_in_season == season_ep_ids.len(); // Save this info in a labeled sticky note, meaning we do this step next

            let _ = db::transaction(async |_| {
                // Save this info in a labeled sticky note, meaning we do this step next
                if let Some(wallet_id) = db::table("wallets") // Do this step, meaning we do this step next
                    .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
                    .select(["id"]) // Do this step, meaning we do this step next
                    .first::<i64>() // Do this step, meaning we do this step next
                    .await?
                // Wait patiently until the task finishes, meaning we do this step next
                {
                    // Open the box for this step, meaning we do this step next
                    if is_series {
                        // Ask a yes/no question before moving on, meaning we do this step next
                        let today_ep_rewards = db::table("point_ledger") // Do this step, meaning we do this step next
                            .filter(col("wallet_id").eq(wallet_id)) // Do this step, meaning we do this step next
                            .filter(col("event_id").like("ep_complete:%")) // Do this step, meaning we do this step next
                            .filter(col("created_at").ge(today_start.as_str())) // Do this step, meaning we do this step next
                            .count() // Count how many rows match, meaning we do this step next
                            .await?; // Wait patiently until the task finishes, meaning we do this step next

                        let event_id = format!("ep_complete:{user_id}:{episode_id}"); // Save this info in a labeled sticky note, meaning we do this step next
                        let already_credited = db::table("point_ledger") // Do this step, meaning we do this step next
                            .filter(col("event_id").eq(event_id.as_str())) // Do this step, meaning we do this step next
                            .select(["id"]) // Do this step, meaning we do this step next
                            .first::<i64>() // Do this step, meaning we do this step next
                            .await? // Wait patiently until the task finishes, meaning we do this step next
                            .is_some(); // Do this step, meaning we do this step next

                        let ep_rule_raw: Option<String> = db::table("reward_rules")
                            .filter(col("code").eq("episode_complete"))
                            .filter(col("is_active").eq(true))
                            .select(["config_json"])
                            .first()
                            .await
                            .ok()
                            .flatten();
                        let ep_rule = ep_rule_raw.and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
                        let ep_max_per_day = ep_rule
                            .as_ref()
                            .and_then(|v| v.get("max_per_day").and_then(|x| x.as_u64()))
                            .unwrap_or(10);

                        if today_ep_rewards < ep_max_per_day && !already_credited {
                            let ep_pts = ep_rule
                                .as_ref()
                                .and_then(|v| v.get("points").and_then(|x| x.as_i64()))
                                .unwrap_or(3);
                            // Ask a yes/no question before moving on, meaning we do this step next
                            credit_points(
                                // Do this step, meaning we do this step next
                                wallet_id,                   // Do this step, meaning we do this step next
                                ep_pts,                      // Do this step, meaning we do this step next
                                &event_id,                   // Do this step, meaning we do this step next
                                "Episode completion reward", // Do this step, meaning we do this step next
                                None,                        // Do this step, meaning we do this step next
                                true,                        // Do this step, meaning we do this step next
                                90,                          // Do this step, meaning we do this step next
                            ) // Do this step, meaning we do this step next
                            .await // Wait patiently until the task finishes, meaning we do this step next
                            .map_err(|e| laravel::Error::msg(e.to_string()))?; // Do this step, meaning we do this step next
                            points_earned += ep_pts; // Do this step, meaning we do this step next
                        } // Close the box for this step, meaning we do this step next
                    } // Close the box for this step, meaning we do this step next

                    if entire_season_done {
                        // Ask a yes/no question before moving on, meaning we do this step next
                        let today_season_rewards = db::table("point_ledger") // Do this step, meaning we do this step next
                            .filter(col("wallet_id").eq(wallet_id)) // Do this step, meaning we do this step next
                            .filter(col("event_id").like("season_complete:%")) // Do this step, meaning we do this step next
                            .filter(col("created_at").ge(today_start.as_str())) // Do this step, meaning we do this step next
                            .count() // Count how many rows match, meaning we do this step next
                            .await?; // Wait patiently until the task finishes, meaning we do this step next

                        let season_event_id = format!("season_complete:{user_id}:{}", ep.season_id); // Save this info in a labeled sticky note, meaning we do this step next
                        let season_already_credited = db::table("point_ledger") // Do this step, meaning we do this step next
                            .filter(col("event_id").eq(season_event_id.as_str())) // Do this step, meaning we do this step next
                            .select(["id"]) // Do this step, meaning we do this step next
                            .first::<i64>() // Do this step, meaning we do this step next
                            .await? // Wait patiently until the task finishes, meaning we do this step next
                            .is_some(); // Do this step, meaning we do this step next

                        let season_rule_raw: Option<String> = db::table("reward_rules")
                            .filter(col("code").eq("season_complete"))
                            .filter(col("is_active").eq(true))
                            .select(["config_json"])
                            .first()
                            .await
                            .ok()
                            .flatten();
                        let season_rule =
                            season_rule_raw.and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
                        let season_max_per_day = season_rule
                            .as_ref()
                            .and_then(|v| v.get("max_per_day").and_then(|x| x.as_u64()))
                            .unwrap_or(1);

                        if today_season_rewards < season_max_per_day && !season_already_credited {
                            let season_pts = season_rule
                                .as_ref()
                                .and_then(|v| v.get("points").and_then(|x| x.as_i64()))
                                .unwrap_or(50);
                            // Ask a yes/no question before moving on, meaning we do this step next
                            credit_points(
                                // Do this step, meaning we do this step next
                                wallet_id,        // Do this step, meaning we do this step next
                                season_pts,       // Do this step, meaning we do this step next
                                &season_event_id, // Do this step, meaning we do this step next
                                "Full season / movie completion bonus", // Do this step, meaning we do this step next
                                None,             // Do this step, meaning we do this step next
                                true,             // Do this step, meaning we do this step next
                                90,               // Do this step, meaning we do this step next
                            ) // Do this step, meaning we do this step next
                            .await // Wait patiently until the task finishes, meaning we do this step next
                            .map_err(|e| laravel::Error::msg(e.to_string()))?; // Do this step, meaning we do this step next
                            points_earned += season_pts; // Do this step, meaning we do this step next
                        } // Close the box for this step, meaning we do this step next
                    } // Close the box for this step, meaning we do this step next
                } // Close the box for this step, meaning we do this step next
                Ok::<(), laravel::Error>(()) // Do this step, meaning we do this step next
            }) // Do this step, meaning we do this step next
            .await; // Wait patiently until the task finishes, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    Ok(Response::new(laravel::http::Json(
        json!({ // Send the final answer back to the screen, meaning we do this step next
            "episode_id": episode_id, // Do this step, meaning we do this step next
            "percent_played": percent, // Do this step, meaning we do this step next
            "completed": completed, // Do this step, meaning we do this step next
            "points_earned": points_earned, // Do this step, meaning we do this step next
        }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next
