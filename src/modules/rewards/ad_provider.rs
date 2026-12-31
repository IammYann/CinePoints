use serde::{Deserialize, Serialize}; // Grab the tools we need from the toolbox, meaning we do this step next

#[derive(Debug, Clone, Serialize, Deserialize)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `AdStartResponse` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct AdStartResponse {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub provider: String,       // Make this visible outside this file, meaning we do this step next
    pub external_ad_id: String, // Make this visible outside this file, meaning we do this step next
    pub reward_points: i64,     // Make this visible outside this file, meaning we do this step next
    pub signature: String,
} // Close the box for this step, meaning we do this step next

#[derive(Debug, Clone, Copy, PartialEq, Eq)] // Special label that gives Rust superpowers, meaning we do this step next
// Enum `AdVerifyResult` representing a fixed set of possible values., meaning we do this step next
pub enum AdVerifyResult {
    // Make a multiple-choice list, meaning we do this step next
    Confirmed, // Do this step, meaning we do this step next
    Pending,   // Do this step, meaning we do this step next
    Rejected,  // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Trait `AdProvider` defining a shared interface that different providers can implement., meaning we do this step next
pub trait AdProvider: Send + Sync {
    // Write a rulebook that helpers must follow, meaning we do this step next
    fn name(&self) -> &'static str; // Create a helper, meaning we do this step next
    fn start_ad(&self, user_id: i64) -> AdStartResponse; // Create a helper, meaning we do this step next
    fn verify_callback(&self, external_ad_id: &str, signature: &str) -> AdVerifyResult; // Create a helper, meaning we do this step next
} // Close the box for this step, meaning we do this step next

// Data structure `MockAdProvider;` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct MockAdProvider; // Build a labeled lunchbox to hold data, meaning we do this step next

impl AdProvider for MockAdProvider {
    // Teach this lunchbox how to do tricks, meaning we do this step next
    fn name(&self) -> &'static str {
        // Create a helper, meaning we do this step next
        "mock" // Do this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    fn start_ad(&self, user_id: i64) -> AdStartResponse {
        // Create a helper, meaning we do this step next
        let ts = laravel::time::Timestamp::now().as_second(); // Save this info in a labeled sticky note, meaning we do this step next
        let external_ad_id = format!("mock_{user_id}_{ts}");
        let signature = std::env::var("AD_PROVIDER_SECRET")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(|secret| crate::modules::auth::token::hmac_sha256_hex(secret.as_bytes(), external_ad_id.as_bytes()))
            .unwrap_or_default();
        AdStartResponse {
            // Do this step, meaning we do this step next
            provider: "mock".to_string(), // Do this step, meaning we do this step next
            external_ad_id,               // Do this step, meaning we do this step next
            reward_points: 10,            // Do this step, meaning we do this step next
            signature,
        } // Close the box for this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next

    fn verify_callback(&self, external_ad_id: &str, signature: &str) -> AdVerifyResult {
        // Create a helper, meaning we do this step next
        let Ok(secret) = std::env::var("AD_PROVIDER_SECRET") else {
            return AdVerifyResult::Rejected;
        };
        if secret.trim().is_empty() {
            return AdVerifyResult::Rejected;
        }
        let expected = crate::modules::auth::token::hmac_sha256_hex(secret.as_bytes(), external_ad_id.as_bytes());
        if signature == expected {
            AdVerifyResult::Confirmed // Do this step, meaning we do this step next
        } else if signature == "pending" {
            // Do this step, meaning we do this step next
            AdVerifyResult::Pending // Do this step, meaning we do this step next
        } else {
            // Do this step, meaning we do this step next
            AdVerifyResult::Rejected // Do this step, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next
