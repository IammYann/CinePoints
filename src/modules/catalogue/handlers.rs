use laravel::db::{self, col, values}; // Grab the tools we need from the toolbox, meaning we do this step next
use laravel::prelude::*; // Grab the tools we need from the toolbox, meaning we do this step next
use serde_json::json; // Grab the tools we need from the toolbox, meaning we do this step next

#[laravel::input] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `WatchlistInput` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct WatchlistInput {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub drama_id: i64, // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[laravel::query] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `DramaQuery` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct DramaQuery {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub q: Option<String>, // Make this visible outside this file, meaning we do this step next
    pub genre: Option<String>,
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `genres`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn genres(_req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    #[derive(db::FromRow, serde::Serialize)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `GenreRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct GenreRow {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        id: i64,      // Do this step, meaning we do this step next
        name: String, // Do this step, meaning we do this step next
        slug: String, // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let items: Vec<GenreRow> = db::table("genres") // Do this step, meaning we do this step next
        .select(["id", "name", "slug"]) // Do this step, meaning we do this step next
        .order_by("name") // Do this step, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(json!({ "genres": items })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `dramas`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn dramas(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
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

    let mut q = db::table("dramas") // Do this step, meaning we do this step next
        .filter(col("is_published").eq(true)) // Do this step, meaning we do this step next
        .select([
            "id",
            "title",
            "slug",
            "description",
            "thumbnail_url",
            "is_premium",
            "unlock_cost_points",
        ]); // Only pick out these specific columns, meaning we do this step next

    let mut genre_drama_ids: Option<Vec<i64>> = None;
    if let Ok(query) = req.query::<DramaQuery>().await {
        // Ask a yes/no question before moving on, meaning we do this step next
        if let Some(search) = query.q {
            // Ask a yes/no question before moving on, meaning we do this step next
            let pattern = format!("%{search}%"); // Save this info in a labeled sticky note, meaning we do this step next
            q = q.filter(col("title").like(pattern)); // Only look at rows that match this rule, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
        if let Some(genre_slug) = query.genre.filter(|g| !g.trim().is_empty()) {
            let gid: Option<i64> = db::table("genres")
                .filter(col("slug").eq(genre_slug.trim()))
                .select(["id"])
                .first()
                .await?;
            if let Some(gid) = gid {
                let ids: Vec<i64> = db::table("drama_genre")
                    .filter(col("genre_id").eq(gid))
                    .select(["drama_id"])
                    .get()
                    .await?;
                genre_drama_ids = Some(ids);
            } else {
                genre_drama_ids = Some(Vec::new());
            }
        }
    } // Close the box for this step, meaning we do this step next

    let items: Vec<DramaRow> = q.order_by("id").get().await?; // Save this info in a labeled sticky note, meaning we do this step next
    let items: Vec<DramaRow> = match genre_drama_ids {
        Some(ids) => items.into_iter().filter(|d| ids.contains(&d.id)).collect(),
        None => items,
    };
    let mut result = Vec::with_capacity(items.len()); // Save this info in a labeled sticky note, meaning we do this step next
    for d in items {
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

// Async HTTP/service handler `drama_detail`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn drama_detail(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id: i64 = crate::modules::auth::token::extract_user_id(&req) // Do this step, meaning we do this step next
        .unwrap_or(0); // Do this step, meaning we do this step next
    let slug = req.route("slug").unwrap_or_default(); // Grab the ID or name from the web address, meaning we do this step next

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

    let drama: Option<DramaRow> = db::table("dramas") // Do this step, meaning we do this step next
        .filter(col("slug").eq(slug)) // Do this step, meaning we do this step next
        .select([
            "id",
            "title",
            "slug",
            "description",
            "thumbnail_url",
            "is_premium",
            "unlock_cost_points",
        ]) // Do this step, meaning we do this step next
        .first() // Grab just the first matching row, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    let Some(drama) = drama else {
        // Save this info in a labeled sticky note, meaning we do this step next
        return Ok(Response::new(laravel::http::Json(json!({ "error": "drama not found" }))).with_status(404)); // Stop here and send this answer back right away, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    #[derive(db::FromRow, serde::Serialize)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `SeasonRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct SeasonRow {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        id: i64,               // Do this step, meaning we do this step next
        season_number: i32,    // Do this step, meaning we do this step next
        title: Option<String>, // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let seasons: Vec<SeasonRow> = db::table("seasons") // Do this step, meaning we do this step next
        .filter(col("drama_id").eq(drama.id)) // Do this step, meaning we do this step next
        .select(["id", "season_number", "title"]) // Do this step, meaning we do this step next
        .order_by("season_number") // Do this step, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    #[derive(db::FromRow, serde::Serialize)] // Special label that gives Rust superpowers, meaning we do this step next
    // Data structure `EpisodeRow` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
    struct EpisodeRow {
        // Build a labeled lunchbox to hold data, meaning we do this step next
        id: i64,                  // Do this step, meaning we do this step next
        season_id: i64,           // Do this step, meaning we do this step next
        episode_number: i32,      // Do this step, meaning we do this step next
        title: String,            // Do this step, meaning we do this step next
        hls_manifest_key: String, // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let mut episodes: Vec<EpisodeRow> = Vec::new(); // Save this info in a labeled sticky note, meaning we do this step next
    for season in &seasons {
        // Do this once for every item in the list, meaning we do this step next
        let mut season_eps: Vec<EpisodeRow> = db::table("episodes") // Do this step, meaning we do this step next
            .filter(col("season_id").eq(season.id)) // Do this step, meaning we do this step next
            .select(["id", "season_id", "episode_number", "title", "hls_manifest_key"]) // Do this step, meaning we do this step next
            .order_by("episode_number") // Do this step, meaning we do this step next
            .get() // Grab every matching row in a list, meaning we do this step next
            .await?; // Wait patiently until the task finishes, meaning we do this step next
        episodes.append(&mut season_eps); // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    let movie_url = episodes.first().map(|e| e.hls_manifest_key.clone()); // Save this info in a labeled sticky note, meaning we do this step next
    let first_ep_id = episodes.first().map(|e| e.id); // Save this info in a labeled sticky note, meaning we do this step next
    let is_unlocked = if !drama.is_premium {
        // Save this info in a labeled sticky note, meaning we do this step next
        true // Do this step, meaning we do this step next
    } else if let (Some(ep_id), true) = (first_ep_id, user_id > 0) {
        // Do this step, meaning we do this step next
        db::table("episode_unlocks") // Do this step, meaning we do this step next
            .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
            .filter(col("episode_id").eq(ep_id)) // Do this step, meaning we do this step next
            .select(["id"]) // Do this step, meaning we do this step next
            .first::<i64>() // Do this step, meaning we do this step next
            .await? // Wait patiently until the task finishes, meaning we do this step next
            .is_some() // Do this step, meaning we do this step next
    } else {
        // Do this step, meaning we do this step next
        false // Do this step, meaning we do this step next
    }; // Close the box for this step, meaning we do this step next

    let movie_url = if is_unlocked {
        episodes.first().map(|e| e.hls_manifest_key.clone())
    } else {
        None
    };
    if !is_unlocked {
        for ep in &mut episodes {
            ep.hls_manifest_key.clear();
        }
    }

    Ok(Response::new(laravel::http::Json(
        json!({ // Send the final answer back to the screen, meaning we do this step next
            "drama": drama, // Do this step, meaning we do this step next
            "seasons": seasons, // Do this step, meaning we do this step next
            "episodes": episodes, // Do this step, meaning we do this step next
            "movie_url": movie_url, // Do this step, meaning we do this step next
            "is_unlocked": is_unlocked, // Do this step, meaning we do this step next
        }),
    ))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `watchlist_index`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn watchlist_index(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };

    let drama_ids: Vec<i64> = db::table("watchlist") // Do this step, meaning we do this step next
        .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
        .select(["drama_id"]) // Do this step, meaning we do this step next
        .get() // Grab every matching row in a list, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(json!({ "drama_ids": drama_ids })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `watchlist_store`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn watchlist_store(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };
    let input: WatchlistInput = req.json()?; // Unpack the box of data the user sent us, meaning we do this step next

    let exists = db::table("watchlist") // Create a variable, like saving a value in a labeled box
        .filter(col("user_id").eq(user_id)) // Filter rows, like saying only give me the ones that match
        .filter(col("drama_id").eq(input.drama_id)) // Filter rows, like saying only give me the ones that match
        .select(["drama_id"]) // Select columns, like choosing which fields to read
        .first::<i64>() // Execute this step, like running the next instruction in the recipe
        .await? // Wait for the async database call, like pausing until the answer comes back
        .is_some(); // Execute this step, like running the next instruction in the recipe

    if !exists {
        // Conditional check, like asking a yes-or-no question before acting
        db::table("watchlist") // Execute this step, like running the next instruction in the recipe
            .insert(
                values! { // Execute this step, like running the next instruction in the recipe
                    "user_id": user_id, // Execute this step, like running the next instruction in the recipe
                    "drama_id": input.drama_id, // Execute this step, like running the next instruction in the recipe
                    "created_at": laravel::time::Timestamp::now(), // Execute this step, like running the next instruction in the recipe
                },
            ) // Execute this step, like running the next instruction in the recipe
            .await?; // Wait for the async database call, like pausing until the answer comes back
    } // End of the code block, like closing the folder

    Ok(Response::new(laravel::http::Json(json!({ "added": true }))).with_status(201)) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Async HTTP/service handler `watchlist_destroy`: processes the request and returns a JSON response or Result., meaning we pack the answer as JSON and send it to the screen
pub async fn watchlist_destroy(req: Request) -> laravel::Result<Response> {
    // Create a helper that can wait for slow tasks, meaning we do this step next
    let user_id = match crate::modules::auth::token::require_user_id(&req) {
        Ok(id) => id,
        Err(resp) => return Ok(resp),
    };
    let drama_id: i64 = req.route("drama_id").and_then(|v| v.parse().ok()).unwrap_or(0); // Grab the ID or name from the web address, meaning we do this step next

    db::table("watchlist") // Do this step, meaning we do this step next
        .filter(col("user_id").eq(user_id)) // Do this step, meaning we do this step next
        .filter(col("drama_id").eq(drama_id)) // Do this step, meaning we do this step next
        .delete() // Erase this line from the notebook, meaning we do this step next
        .await?; // Wait patiently until the task finishes, meaning we do this step next

    Ok(Response::new(laravel::http::Json(json!({ "removed": true })))) // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

pub async fn continue_watching(req: Request) -> laravel::Result<Response> {
    // Define an async function, like a task that can wait for the database without freezing
    let user_id: i64 = crate::modules::auth::token::extract_user_id(&req) // Execute this step, like running the next instruction in the recipe
        .unwrap_or(0); // Execute this step, like running the next instruction in the recipe
    if user_id == 0 {
        // Conditional check, like asking a yes-or-no question before acting
        return Ok(Response::new(laravel::http::Json(json!({ "items": [] })))); // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder

    #[derive(db::FromRow)] // Attribute macro, like a sticky note giving Rust extra instructions
    struct ProgressRow {
        // Define a struct, like a custom container with labeled fields
        episode_id: i64,       // Execute this step, like running the next instruction in the recipe
        position_seconds: i32, // Execute this step, like running the next instruction in the recipe
        completed: bool,       // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder

    let rows: Vec<ProgressRow> = db::table("watch_progress") // Create a variable, like saving a value in a labeled box
        .filter(col("user_id").eq(user_id)) // Filter rows, like saying only give me the ones that match
        .select(["episode_id", "position_seconds", "completed"]) // Select columns, like choosing which fields to read
        .order_by("id") // Execute this step, like running the next instruction in the recipe
        .get() // Execute this step, like running the next instruction in the recipe
        .await?; // Wait for the async database call, like pausing until the answer comes back

    let mut items = Vec::new(); // Create a variable, like saving a value in a labeled box
    let mut seen_dramas = std::collections::HashSet::new(); // Create a variable, like saving a value in a labeled box
    for r in rows.into_iter().rev() {
        // Execute this step, like running the next instruction in the recipe
        #[derive(db::FromRow)]
        struct EpInfo {
            season_id: i64,
            duration_seconds: i32,
        }
        let ep_info: Option<EpInfo> = db::table("episodes") // Create a variable, like saving a value in a labeled box
            .filter(col("id").eq(r.episode_id)) // Filter rows, like saying only give me the ones that match
            .select(["season_id", "duration_seconds"]) // Select columns, like choosing which fields to read
            .first() // Execute this step, like running the next instruction in the recipe
            .await?; // Wait for the async database call, like pausing until the answer comes back
        let Some(ep_info) = ep_info else { continue }; // Create a variable, like saving a value in a labeled box
        let sid = ep_info.season_id;
        let drama_id: Option<i64> = db::table("seasons") // Create a variable, like saving a value in a labeled box
            .filter(col("id").eq(sid)) // Filter rows, like saying only give me the ones that match
            .select(["drama_id"]) // Select columns, like choosing which fields to read
            .first() // Execute this step, like running the next instruction in the recipe
            .await?; // Wait for the async database call, like pausing until the answer comes back
        let Some(did) = drama_id else { continue }; // Create a variable, like saving a value in a labeled box
        if !seen_dramas.insert(did) {
            // Conditional check, like asking a yes-or-no question before acting
            continue; // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
        #[derive(db::FromRow, serde::Serialize)] // Attribute macro, like a sticky note giving Rust extra instructions
        struct DRow {
            // Define a struct, like a custom container with labeled fields
            id: i64,                       // Execute this step, like running the next instruction in the recipe
            title: String,                 // Execute this step, like running the next instruction in the recipe
            slug: String,                  // Execute this step, like running the next instruction in the recipe
            thumbnail_url: Option<String>, // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
        if let Some(d) = db::table("dramas") // Conditional check, like asking a yes-or-no question before acting
            .filter(col("id").eq(did)) // Filter rows, like saying only give me the ones that match
            .select(["id", "title", "slug", "thumbnail_url"]) // Select columns, like choosing which fields to read
            .first::<DRow>() // Execute this step, like running the next instruction in the recipe
            .await?
        // Wait for the async database call, like pausing until the answer comes back
        {
            // Start of a code block, like opening a folder for these steps
            items.push(
                json!({ // Execute this step, like running the next instruction in the recipe
                    "drama_id": d.id, // Execute this step, like running the next instruction in the recipe
                    "title": d.title, // Execute this step, like running the next instruction in the recipe
                    "slug": d.slug, // Execute this step, like running the next instruction in the recipe
                    "thumbnail_url": d.thumbnail_url, // Execute this step, like running the next instruction in the recipe
                    "episode_id": r.episode_id, // Execute this step, like running the next instruction in the recipe
                    "position_seconds": r.position_seconds, // Execute this step, like running the next instruction in the recipe
                    "percent_played": if r.completed { 100 } else if ep_info.duration_seconds > 0 { ((r.position_seconds as f64 / ep_info.duration_seconds as f64) * 100.0).round().clamp(0.0, 99.0) as i32 } else { 0 }, // Execute this step, like running the next instruction in the recipe
                }),
            ); // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
    } // End of the code block, like closing the folder

    Ok(Response::new(laravel::http::Json(json!({ "items": items })))) // Return success, like handing back the finished result
} // End of the code block, like closing the folder
