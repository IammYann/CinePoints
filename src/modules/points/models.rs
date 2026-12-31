use serde::{Deserialize, Serialize}; // Grab the tools we need from the toolbox, meaning we do this step next

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)] // Special label that gives Rust superpowers, meaning we do this step next
#[serde(rename_all = "snake_case")] // Special label that gives Rust superpowers, meaning we do this step next
// Enum `EntryType` representing a fixed set of possible values., meaning we do this step next
pub enum EntryType {
    // Make a multiple-choice list, meaning we do this step next
    Earned,   // Do this step, meaning we do this step next
    Spent,    // Do this step, meaning we do this step next
    Expired,  // Do this step, meaning we do this step next
    Reversed, // Do this step, meaning we do this step next
    Adjusted, // Do this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

impl EntryType {
    // Teach this lunchbox how to do tricks, meaning we do this step next
    // Helper function `as_str`., meaning we do this step next
    pub fn as_str(&self) -> &'static str {
        // Create a helper, meaning we do this step next
        match self {
            // Pick the right path based on what happened, meaning we do this step next
            Self::Earned => "earned",     // Do this step, meaning we do this step next
            Self::Spent => "spent",       // Do this step, meaning we do this step next
            Self::Expired => "expired",   // Do this step, meaning we do this step next
            Self::Reversed => "reversed", // Do this step, meaning we do this step next
            Self::Adjusted => "adjusted", // Do this step, meaning we do this step next
        } // Close the box for this step, meaning we do this step next
    } // Close the box for this step, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(Debug, Clone, Serialize, Deserialize)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `WalletSummary` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct WalletSummary {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub wallet_id: i64,         // Make this visible outside this file, meaning we do this step next
    pub available_balance: i64, // Make this visible outside this file, meaning we do this step next
    pub pending_balance: i64,   // Make this visible outside this file, meaning we do this step next
    pub expiring_soon: i64,     // Make this visible outside this file, meaning we do this step next
    pub is_frozen: bool,        // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(Debug, Clone, Serialize, Deserialize)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `LedgerEntryView` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct LedgerEntryView {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub id: i64,             // Make this visible outside this file, meaning we do this step next
    pub entry_type: String,  // Make this visible outside this file, meaning we do this step next
    pub amount: i64,         // Make this visible outside this file, meaning we do this step next
    pub balance_before: i64, // Make this visible outside this file, meaning we do this step next
    pub balance_after: i64,  // Make this visible outside this file, meaning we do this step next
    pub event_id: String,    // Make this visible outside this file, meaning we do this step next
    pub reason: String,      // Make this visible outside this file, meaning we do this step next
    pub created_at: String,  // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next

#[derive(Debug, Clone, Serialize, Deserialize)] // Special label that gives Rust superpowers, meaning we do this step next
// Data structure `RedemptionResult` used to hold/serialize database or request data., meaning a labeled lunchbox that holds related info
pub struct RedemptionResult {
    // Build a labeled lunchbox to hold data, meaning we do this step next
    pub redemption_id: i64, // Make this visible outside this file, meaning we do this step next
    pub episode_id: i64,    // Make this visible outside this file, meaning we do this step next
    pub points_spent: i64,  // Make this visible outside this file, meaning we do this step next
    pub balance_after: i64, // Make this visible outside this file, meaning we do this step next
    pub status: String,     // Make this visible outside this file, meaning we do this step next
} // Close the box for this step, meaning we do this step next
