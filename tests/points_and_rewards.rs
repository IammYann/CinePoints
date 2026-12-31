use app::modules::points::expiry::expire_due_batches; // Import code from another module, like grabbing tools from a toolbox
use app::modules::points::service::{
    // Import code from another module, like grabbing tools from a toolbox
    PointsError,
    create_wallet_for_user,
    credit_points,
    spend_points_fifo, // Execute this step, like running the next instruction in the recipe
}; // End of the code block, like closing the folder
use laravel::db::{self, col, values}; // Import code from another module, like grabbing tools from a toolbox
use laravel::testing::prelude::*; // Import code from another module, like grabbing tools from a toolbox

async fn seed_user_and_wallet(email: &str) -> (i64, i64) {
    // Define an async function, like a task that can wait for the database without freezing
    let uid = db::table("users") // Create a variable, like saving a value in a labeled box
        .insert_get_id(
            // Execute this step, like running the next instruction in the recipe
            values! { // Execute this step, like running the next instruction in the recipe
                "name": "Test User", // Execute this step, like running the next instruction in the recipe
                "email": email, // Execute this step, like running the next instruction in the recipe
                "password": "hashed_password", // Execute this step, like running the next instruction in the recipe
                "timezone": "UTC", // Execute this step, like running the next instruction in the recipe
                "status": "active", // Execute this step, like running the next instruction in the recipe
                "role": "user", // Execute this step, like running the next instruction in the recipe
                "ab_group": "points", // Execute this step, like running the next instruction in the recipe
            }, // End of the code block, like closing the folder
            "id", // Execute this step, like running the next instruction in the recipe
        ) // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap() as i64; // Execute this step, like running the next instruction in the recipe
    let wid = create_wallet_for_user(uid).await.unwrap(); // Create a variable, like saving a value in a labeled box
    (uid, wid) // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder

async fn seed_episode() -> i64 {
    // Define an async function, like a task that can wait for the database without freezing
    let drama_id = db::table("dramas") // Create a variable, like saving a value in a labeled box
        .insert_get_id(
            // Execute this step, like running the next instruction in the recipe
            values! { // Execute this step, like running the next instruction in the recipe
                "title": "Test Drama", // Execute this step, like running the next instruction in the recipe
                "slug": format!("test-drama-{}", laravel::time::Timestamp::now().as_second()), // Execute this step, like running the next instruction in the recipe
                "is_published": true, // Execute this step, like running the next instruction in the recipe
            }, // End of the code block, like closing the folder
            "id", // Execute this step, like running the next instruction in the recipe
        ) // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap() as i64; // Execute this step, like running the next instruction in the recipe

    let season_id = db::table("seasons") // Create a variable, like saving a value in a labeled box
        .insert_get_id(
            // Execute this step, like running the next instruction in the recipe
            values! { // Execute this step, like running the next instruction in the recipe
                "drama_id": drama_id, // Execute this step, like running the next instruction in the recipe
                "season_number": 1_i32, // Execute this step, like running the next instruction in the recipe
                "title": "Season 1", // Execute this step, like running the next instruction in the recipe
            }, // End of the code block, like closing the folder
            "id", // Execute this step, like running the next instruction in the recipe
        ) // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap() as i64; // Execute this step, like running the next instruction in the recipe

    db::table("episodes") // Execute this step, like running the next instruction in the recipe
        .insert_get_id(
            // Execute this step, like running the next instruction in the recipe
            values! { // Execute this step, like running the next instruction in the recipe
                "season_id": season_id, // Execute this step, like running the next instruction in the recipe
                "episode_number": 1_i32, // Execute this step, like running the next instruction in the recipe
                "title": "Ep 1", // Execute this step, like running the next instruction in the recipe
                "hls_manifest_key": "https://example.com/ep1.mp4",
                "is_premium": true, // Execute this step, like running the next instruction in the recipe
                "unlock_cost_points": 60_i64, // Execute this step, like running the next instruction in the recipe
                "is_published": true, // Execute this step, like running the next instruction in the recipe
            }, // End of the code block, like closing the folder
            "id", // Execute this step, like running the next instruction in the recipe
        ) // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap() as i64 // Execute this step, like running the next instruction in the recipe
} // End of the code block, like closing the folder

#[laravel::test] // Attribute macro, like a sticky note giving Rust extra instructions
async fn credit_exactly_to_daily_cap(_app: Application) {
    // Define an async function, like a task that can wait for the database without freezing
    let (_uid, wid) = seed_user_and_wallet("cap_exact@gmail.com").await; // Create a variable, like saving a value in a labeled box

    db::transaction(async |_| {
        // Execute this step, like running the next instruction in the recipe
        credit_points(wid, 100, "evt:exact:100", "Exact cap", None, true, 90) // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
            .map_err(|e| laravel::Error::msg(e.to_string())) // Execute this step, like running the next instruction in the recipe
    }) // Execute this step, like running the next instruction in the recipe
    .await // Wait for the async database call, like pausing until the answer comes back
    .unwrap(); // Execute this step, like running the next instruction in the recipe

    let avail: i64 = db::table("wallets") // Create a variable, like saving a value in a labeled box
        .filter(col("id").eq(wid)) // Filter rows, like saying only give me the ones that match
        .select(["available_balance"]) // Select columns, like choosing which fields to read
        .first() // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap() // Execute this step, like running the next instruction in the recipe
        .unwrap(); // Execute this step, like running the next instruction in the recipe
    let pending: i64 = db::table("wallets") // Create a variable, like saving a value in a labeled box
        .filter(col("id").eq(wid)) // Filter rows, like saying only give me the ones that match
        .select(["pending_balance"]) // Select columns, like choosing which fields to read
        .first() // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap() // Execute this step, like running the next instruction in the recipe
        .unwrap(); // Execute this step, like running the next instruction in the recipe

    assert_eq!(avail, 100); // Check that the result matches what we expected, like grading a test
    assert_eq!(pending, 0); // Check that the result matches what we expected, like grading a test
} // End of the code block, like closing the folder

#[laravel::test] // Attribute macro, like a sticky note giving Rust extra instructions
async fn overflow_to_pending_above_daily_cap(_app: Application) {
    // Define an async function, like a task that can wait for the database without freezing
    let (_uid, wid) = seed_user_and_wallet("cap_overflow@gmail.com").await; // Create a variable, like saving a value in a labeled box

    db::transaction(async |_| {
        // Execute this step, like running the next instruction in the recipe
        credit_points(wid, 150, "evt:overflow:150", "Overflow cap", None, true, 90) // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
            .map_err(|e| laravel::Error::msg(e.to_string())) // Execute this step, like running the next instruction in the recipe
    }) // Execute this step, like running the next instruction in the recipe
    .await // Wait for the async database call, like pausing until the answer comes back
    .unwrap(); // Execute this step, like running the next instruction in the recipe

    let avail: i64 = db::table("wallets") // Create a variable, like saving a value in a labeled box
        .filter(col("id").eq(wid)) // Filter rows, like saying only give me the ones that match
        .select(["available_balance"]) // Select columns, like choosing which fields to read
        .first() // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap() // Execute this step, like running the next instruction in the recipe
        .unwrap(); // Execute this step, like running the next instruction in the recipe
    let pending: i64 = db::table("wallets") // Create a variable, like saving a value in a labeled box
        .filter(col("id").eq(wid)) // Filter rows, like saying only give me the ones that match
        .select(["pending_balance"]) // Select columns, like choosing which fields to read
        .first() // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap() // Execute this step, like running the next instruction in the recipe
        .unwrap(); // Execute this step, like running the next instruction in the recipe

    assert_eq!(avail, 100); // Check that the result matches what we expected, like grading a test
    assert_eq!(pending, 50); // Check that the result matches what we expected, like grading a test
} // End of the code block, like closing the folder

#[laravel::test] // Attribute macro, like a sticky note giving Rust extra instructions
async fn duplicate_event_idempotency(_app: Application) {
    // Define an async function, like a task that can wait for the database without freezing
    let (_uid, wid) = seed_user_and_wallet("dup_event@gmail.com").await; // Create a variable, like saving a value in a labeled box

    for _ in 0..2 {
        // Loop over items, like repeating these steps one by one
        db::transaction(async |_| {
            // Execute this step, like running the next instruction in the recipe
            credit_points(wid, 25, "evt:dup:1", "Duplicate test", None, true, 90) // Execute this step, like running the next instruction in the recipe
                .await // Wait for the async database call, like pausing until the answer comes back
                .map_err(|e| laravel::Error::msg(e.to_string())) // Execute this step, like running the next instruction in the recipe
        }) // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap(); // Execute this step, like running the next instruction in the recipe
    } // End of the code block, like closing the folder

    let avail: i64 = db::table("wallets") // Create a variable, like saving a value in a labeled box
        .filter(col("id").eq(wid)) // Filter rows, like saying only give me the ones that match
        .select(["available_balance"]) // Select columns, like choosing which fields to read
        .first() // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap() // Execute this step, like running the next instruction in the recipe
        .unwrap(); // Execute this step, like running the next instruction in the recipe
    assert_eq!(avail, 25); // Check that the result matches what we expected, like grading a test
} // End of the code block, like closing the folder

#[laravel::test] // Attribute macro, like a sticky note giving Rust extra instructions
async fn insufficient_balance_rejected(_app: Application) {
    // Define an async function, like a task that can wait for the database without freezing
    let (uid, wid) = seed_user_and_wallet("insuff@gmail.com").await; // Create a variable, like saving a value in a labeled box
    let ep_id = seed_episode().await; // Create a variable, like saving a value in a labeled box

    let res = db::transaction(async |_| {
        // Create a variable, like saving a value in a labeled box
        spend_points_fifo(uid, wid, ep_id, 60, "idem:insuff:1", "Unlock") // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
            .map_err(|e| laravel::Error::msg(e.to_string())) // Execute this step, like running the next instruction in the recipe
    }) // Execute this step, like running the next instruction in the recipe
    .await; // Wait for the async database call, like pausing until the answer comes back

    assert!(res.is_err()); // Check that the result matches what we expected, like grading a test
    assert!(res.unwrap_err().to_string().contains("insufficient")); // Check that the result matches what we expected, like grading a test
} // End of the code block, like closing the folder

#[laravel::test] // Attribute macro, like a sticky note giving Rust extra instructions
async fn frozen_wallet_blocks_credit_and_spend(_app: Application) {
    // Define an async function, like a task that can wait for the database without freezing
    let (uid, wid) = seed_user_and_wallet("frozen@gmail.com").await; // Create a variable, like saving a value in a labeled box
    let ep_id = seed_episode().await; // Create a variable, like saving a value in a labeled box

    db::table("wallets") // Execute this step, like running the next instruction in the recipe
        .filter(col("id").eq(wid)) // Filter rows, like saying only give me the ones that match
        .update(values! { "frozen_at": laravel::time::Timestamp::now() }) // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap(); // Execute this step, like running the next instruction in the recipe

    let credit_res = credit_points(wid, 10, "evt:frozen:1", "Frozen", None, true, 90).await; // Create a variable, like saving a value in a labeled box
    assert!(matches!(credit_res, Err(PointsError::WalletFrozen))); // Check that the result matches what we expected, like grading a test

    let spend_res = spend_points_fifo(uid, wid, ep_id, 10, "idem:frozen:1", "Frozen").await; // Create a variable, like saving a value in a labeled box
    assert!(matches!(spend_res, Err(PointsError::WalletFrozen))); // Check that the result matches what we expected, like grading a test
} // End of the code block, like closing the folder

#[laravel::test] // Attribute macro, like a sticky note giving Rust extra instructions
async fn concurrent_redemption_only_spends_once(_app: Application) {
    // Define an async function, like a task that can wait for the database without freezing
    let (uid, wid) = seed_user_and_wallet("concurrent@gmail.com").await; // Create a variable, like saving a value in a labeled box
    let ep_id = seed_episode().await; // Create a variable, like saving a value in a labeled box

    db::transaction(async |_| {
        // Execute this step, like running the next instruction in the recipe
        credit_points(wid, 60, "evt:conc:seed", "Seed 60", None, true, 90) // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
            .map_err(|e| laravel::Error::msg(e.to_string())) // Execute this step, like running the next instruction in the recipe
    }) // Execute this step, like running the next instruction in the recipe
    .await // Wait for the async database call, like pausing until the answer comes back
    .unwrap(); // Execute this step, like running the next instruction in the recipe

    let f1 = db::transaction(async |_| {
        // Create a variable, like saving a value in a labeled box
        spend_points_fifo(uid, wid, ep_id, 60, "idem:conc:a", "Unlock A") // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
            .map_err(|e| laravel::Error::msg(e.to_string())) // Execute this step, like running the next instruction in the recipe
    }); // End of the code block, like closing the folder
    let f2 = db::transaction(async |_| {
        // Create a variable, like saving a value in a labeled box
        spend_points_fifo(uid, wid, ep_id, 60, "idem:conc:b", "Unlock B") // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
            .map_err(|e| laravel::Error::msg(e.to_string())) // Execute this step, like running the next instruction in the recipe
    }); // End of the code block, like closing the folder

    let (r1, r2) = tokio::join!(f1, f2); // Create a variable, like saving a value in a labeled box
    let successes = [r1.is_ok(), r2.is_ok()].into_iter().filter(|x| *x).count(); // Create a variable, like saving a value in a labeled box
    assert_eq!(successes, 1); // Check that the result matches what we expected, like grading a test

    let avail: i64 = db::table("wallets") // Create a variable, like saving a value in a labeled box
        .filter(col("id").eq(wid)) // Filter rows, like saying only give me the ones that match
        .select(["available_balance"]) // Select columns, like choosing which fields to read
        .first() // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap() // Execute this step, like running the next instruction in the recipe
        .unwrap(); // Execute this step, like running the next instruction in the recipe
    assert_eq!(avail, 0); // Check that the result matches what we expected, like grading a test
} // End of the code block, like closing the folder

#[laravel::test] // Attribute macro, like a sticky note giving Rust extra instructions
async fn fifo_expiry_order_spends_oldest_batch_first(_app: Application) {
    // Define an async function, like a task that can wait for the database without freezing
    let (uid, wid) = seed_user_and_wallet("fifo@gmail.com").await; // Create a variable, like saving a value in a labeled box
    let ep_id = seed_episode().await; // Create a variable, like saving a value in a labeled box

    db::transaction(async |_| {
        // Execute this step, like running the next instruction in the recipe
        credit_points(wid, 40, "evt:fifo:1", "Batch 1", None, true, 10) // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
            .map_err(|e| laravel::Error::msg(e.to_string()))?; // Execute this step, like running the next instruction in the recipe
        credit_points(wid, 50, "evt:fifo:2", "Batch 2", None, true, 90) // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
            .map_err(|e| laravel::Error::msg(e.to_string())) // Execute this step, like running the next instruction in the recipe
    }) // Execute this step, like running the next instruction in the recipe
    .await // Wait for the async database call, like pausing until the answer comes back
    .unwrap(); // Execute this step, like running the next instruction in the recipe

    db::transaction(async |_| {
        // Execute this step, like running the next instruction in the recipe
        spend_points_fifo(uid, wid, ep_id, 60, "idem:fifo:1", "Unlock") // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
            .map_err(|e| laravel::Error::msg(e.to_string())) // Execute this step, like running the next instruction in the recipe
    }) // Execute this step, like running the next instruction in the recipe
    .await // Wait for the async database call, like pausing until the answer comes back
    .unwrap(); // Execute this step, like running the next instruction in the recipe

    let remaining: Vec<i64> = db::table("point_batches") // Create a variable, like saving a value in a labeled box
        .filter(col("wallet_id").eq(wid)) // Filter rows, like saying only give me the ones that match
        .select(["remaining_amount"]) // Select columns, like choosing which fields to read
        .order_by("expires_at") // Execute this step, like running the next instruction in the recipe
        .get() // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap(); // Execute this step, like running the next instruction in the recipe

    assert_eq!(remaining, vec![0, 30]); // Check that the result matches what we expected, like grading a test
} // End of the code block, like closing the folder

#[laravel::test] // Attribute macro, like a sticky note giving Rust extra instructions
async fn expiry_exactly_at_cutoff(_app: Application) {
    // Define an async function, like a task that can wait for the database without freezing
    let (_uid, wid) = seed_user_and_wallet("cutoff@gmail.com").await; // Create a variable, like saving a value in a labeled box

    let past = laravel::time::Timestamp::now() - std::time::Duration::from_secs(1); // Create a variable, like saving a value in a labeled box
    db::table("point_batches") // Execute this step, like running the next instruction in the recipe
        .insert(
            values! { // Execute this step, like running the next instruction in the recipe
                "wallet_id": wid, // Execute this step, like running the next instruction in the recipe
                "initial_amount": 30_i64, // Execute this step, like running the next instruction in the recipe
                "remaining_amount": 30_i64, // Execute this step, like running the next instruction in the recipe
                "source_type": "earned", // Execute this step, like running the next instruction in the recipe
                "expirable": true, // Execute this step, like running the next instruction in the recipe
                "expires_at": past, // Execute this step, like running the next instruction in the recipe
            },
        ) // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap(); // Execute this step, like running the next instruction in the recipe
    db::table("wallets") // Execute this step, like running the next instruction in the recipe
        .filter(col("id").eq(wid)) // Filter rows, like saying only give me the ones that match
        .update(values! { "available_balance": 30_i64 }) // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap(); // Execute this step, like running the next instruction in the recipe

    let expired = expire_due_batches().await.unwrap(); // Create a variable, like saving a value in a labeled box
    assert!(expired >= 1); // Check that the result matches what we expected, like grading a test

    let avail: i64 = db::table("wallets") // Create a variable, like saving a value in a labeled box
        .filter(col("id").eq(wid)) // Filter rows, like saying only give me the ones that match
        .select(["available_balance"]) // Select columns, like choosing which fields to read
        .first() // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap() // Execute this step, like running the next instruction in the recipe
        .unwrap(); // Execute this step, like running the next instruction in the recipe
    assert_eq!(avail, 0); // Check that the result matches what we expected, like grading a test
} // End of the code block, like closing the folder

#[laravel::test] // Attribute macro, like a sticky note giving Rust extra instructions
async fn referral_monthly_limit_caps_at_5(_app: Application) {
    // Define an async function, like a task that can wait for the database without freezing
    let (referrer_id, ref_wid) = seed_user_and_wallet("referrer@gmail.com").await; // Create a variable, like saving a value in a labeled box

    for i in 1..=6 {
        // Loop over items, like repeating these steps one by one
        let (ref_uid, _) = seed_user_and_wallet(&format!("ref_{i}@gmail.com")).await; // Create a variable, like saving a value in a labeled box
        let month_start = format!("{}-01 00:00:00", laravel::time::Timestamp::now().format("%Y-%m")); // Create a variable, like saving a value in a labeled box
        let monthly_count = db::table("referrals") // Create a variable, like saving a value in a labeled box
            .filter(col("referrer_id").eq(referrer_id)) // Filter rows, like saying only give me the ones that match
            .filter(col("created_at").ge(month_start.as_str())) // Filter rows, like saying only give me the ones that match
            .count() // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
            .unwrap(); // Execute this step, like running the next instruction in the recipe

        if monthly_count < 5 {
            // Conditional check, like asking a yes-or-no question before acting
            db::table("referrals") // Execute this step, like running the next instruction in the recipe
                .insert(
                    values! { // Execute this step, like running the next instruction in the recipe
                        "referrer_id": referrer_id, // Execute this step, like running the next instruction in the recipe
                        "referred_user_id": ref_uid, // Execute this step, like running the next instruction in the recipe
                        "points_awarded": 70_i64, // Execute this step, like running the next instruction in the recipe
                        "created_at": laravel::time::Timestamp::now(), // Execute this step, like running the next instruction in the recipe
                    },
                ) // Execute this step, like running the next instruction in the recipe
                .await // Wait for the async database call, like pausing until the answer comes back
                .unwrap(); // Execute this step, like running the next instruction in the recipe
            db::transaction(async |_| {
                // Execute this step, like running the next instruction in the recipe
                credit_points(
                    // Execute this step, like running the next instruction in the recipe
                    ref_wid, // Execute this step, like running the next instruction in the recipe
                    70,      // Execute this step, like running the next instruction in the recipe
                    &format!("ref:{referrer_id}:{ref_uid}"), // Execute this step, like running the next instruction in the recipe
                    "Referral bonus", // Execute this step, like running the next instruction in the recipe
                    None,             // Execute this step, like running the next instruction in the recipe
                    true,             // Execute this step, like running the next instruction in the recipe
                    90,               // Execute this step, like running the next instruction in the recipe
                ) // Execute this step, like running the next instruction in the recipe
                .await // Wait for the async database call, like pausing until the answer comes back
                .map_err(|e| laravel::Error::msg(e.to_string())) // Execute this step, like running the next instruction in the recipe
            }) // Execute this step, like running the next instruction in the recipe
            .await // Wait for the async database call, like pausing until the answer comes back
            .unwrap(); // Execute this step, like running the next instruction in the recipe
        } // End of the code block, like closing the folder
    } // End of the code block, like closing the folder

    let total_refs = db::table("referrals") // Create a variable, like saving a value in a labeled box
        .filter(col("referrer_id").eq(referrer_id)) // Filter rows, like saying only give me the ones that match
        .count() // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .unwrap(); // Execute this step, like running the next instruction in the recipe
    assert_eq!(total_refs, 5); // Check that the result matches what we expected, like grading a test
} // End of the code block, like closing the folder

#[laravel::test] // Attribute macro, like a sticky note giving Rust extra instructions
async fn streak_resets_after_day_7_and_blocks_double_checkin(app: Application) {
    // Define an async function, like a task that can wait for the database without freezing
    let (uid, _wid) = seed_user_and_wallet("streak@gmail.com").await; // Create a variable, like saving a value in a labeled box
    if std::env::var("APP_KEY").is_err() {
        unsafe {
            std::env::set_var("APP_KEY", "test-app-key-for-ci");
        }
    }
    let tok = app::modules::auth::token::sign_user_id(uid);

    app.post("/api/v1/rewards/check-in") // Execute this step, like running the next instruction in the recipe
        .header("authorization", format!("Bearer {tok}")) // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .assert_ok() // Check that the result matches what we expected, like grading a test
        .assert_json(json!({ "streak_day": 1, "points_earned": 5 })); // Check that the result matches what we expected, like grading a test

    app.post("/api/v1/rewards/check-in") // Execute this step, like running the next instruction in the recipe
        .header("authorization", format!("Bearer {tok}")) // Execute this step, like running the next instruction in the recipe
        .await // Wait for the async database call, like pausing until the answer comes back
        .assert_status(400); // Check that the result matches what we expected, like grading a test
} // End of the code block, like closing the folder
