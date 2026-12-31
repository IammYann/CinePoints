use laravel::prelude::*; // Import code from another module, like grabbing tools from a toolbox

use crate::modules::{admin, auth, catalogue, fraud, playback, reports, rewards}; // Import code from another module, like grabbing tools from a toolbox

pub fn routes(route: &mut Router) {
    // Define the routes function, like setting up the receptionist desk
    route.prefix("/v1").group(|v1| {
        // Group all routes under /v1, like putting them all in the /v1 hallway
        v1.post("/auth/register", auth::handlers::register); // Register a POST route, like letting the user send new data or trigger an action
        v1.post("/auth/verify-email", auth::handlers::verify_email); // Register a POST route, like letting the user send new data or trigger an action
        v1.post("/auth/login", auth::handlers::login); // Register a POST route, like letting the user send new data or trigger an action
        v1.get("/profile", auth::handlers::profile); // Register a GET route, like letting the user ask to read data
        v1.patch("/profile", auth::handlers::update_profile); // Register a PATCH route, like letting the user update part of something

        v1.get("/genres", catalogue::handlers::genres); // Register a GET route, like letting the user ask to read data
        v1.get("/dramas", catalogue::handlers::dramas); // Register a GET route, like letting the user ask to read data
        v1.get("/dramas/{slug}", catalogue::handlers::drama_detail); // Register a GET route, like letting the user ask to read data
        v1.get("/continue-watching", catalogue::handlers::continue_watching); // Register a GET route, like letting the user ask to read data
        v1.get("/watchlist", catalogue::handlers::watchlist_index); // Register a GET route, like letting the user ask to read data
        v1.post("/watchlist", catalogue::handlers::watchlist_store); // Register a POST route, like letting the user send new data or trigger an action
        v1.delete("/watchlist/{drama_id}", catalogue::handlers::watchlist_destroy); // Register a DELETE route, like letting the user remove something

        v1.get("/episodes/{id}/playback", playback::handlers::playback_url); // Register a GET route, like letting the user ask to read data
        v1.post("/episodes/{id}/progress", playback::handlers::update_progress); // Register a POST route, like letting the user send new data or trigger an action

        v1.get("/wallet", rewards::handlers::wallet_summary); // Register a GET route, like letting the user ask to read data
        v1.get("/wallet/history", rewards::handlers::wallet_history); // Register a GET route, like letting the user ask to read data
        v1.get("/referrals", rewards::handlers::referral_summary); // Register a GET route, like letting the user ask to read data
        v1.post("/rewards/check-in", rewards::handlers::claim_checkin); // Register a POST route, like letting the user send new data or trigger an action
        v1.post("/rewards/ads/start", rewards::handlers::start_ad); // Register a POST route, like letting the user send new data or trigger an action
        v1.post("/rewards/ads/complete", rewards::handlers::complete_ad);
        v1.post("/rewards/redeem", rewards::handlers::redeem_episode); // Register a POST route, like letting the user send new data or trigger an action

        v1.post("/internal/ads/callback", rewards::handlers::ad_callback); // Register a POST route, like letting the user send new data or trigger an action

        v1.get("/admin/users", admin::handlers::list_users); // Register a GET route, like letting the user ask to read data
        v1.post("/admin/users/{id}/promote", admin::handlers::promote_user); // Register a POST route, like letting the user send new data or trigger an action
        v1.post("/admin/users/{id}/demote", admin::handlers::demote_user); // Register a POST route, like letting the user send new data or trigger an action
        v1.get("/admin/users/{id}/history", admin::handlers::user_history); // Register a GET route, like letting the user ask to read data
        v1.get("/admin/rules", admin::handlers::list_rules); // Register a GET route, like letting the user ask to read data
        v1.patch("/admin/rules/{code}", admin::handlers::update_rule); // Register a PATCH route, like letting the user update part of something
        v1.get("/admin/dramas", admin::handlers::list_dramas); // Register a GET route, like letting the user ask to read data
        v1.post("/admin/dramas", admin::handlers::create_drama); // Register a POST route, like letting the user send new data or trigger an action
        v1.patch("/admin/dramas/{id}", admin::handlers::update_drama); // Register a PATCH route, like letting the user update part of something
        v1.post("/admin/dramas/{id}/seasons", admin::handlers::add_season); // Register a POST route, like letting the user send new data or trigger an action
        v1.delete("/admin/seasons/{id}", admin::handlers::delete_season); // Register a DELETE route, like letting the user remove something
        v1.post("/admin/seasons/{id}/episodes", admin::handlers::add_episode); // Register a POST route, like letting the user send new data or trigger an action
        v1.patch("/admin/episodes/{id}", admin::handlers::update_episode); // Register a PATCH route, like letting the user update part of something
        v1.delete("/admin/episodes/{id}", admin::handlers::delete_episode); // Register a DELETE route, like letting the user remove something
        v1.post("/admin/adjustments", admin::handlers::request_adjustment); // Register a POST route, like letting the user send new data or trigger an action
        v1.get("/admin/fraud/queue", fraud::handlers::queue); // Register a GET route, like letting the user ask to read data
        v1.post("/admin/fraud/{id}/resolve", fraud::handlers::resolve); // Register a POST route, like letting the user send new data or trigger an action
        v1.get("/admin/reports/daily", reports::handlers::daily_report); // Register a GET route, like letting the user ask to read data
        v1.get("/admin/reports/weekly", reports::handlers::weekly_report); // Register a GET route, like letting the user ask to read data
    }); // End of the route group, like closing the folder
} // End of the route group, like closing the folder
