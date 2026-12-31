use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PointsCredited {
    pub user_id: i64,
    pub wallet_id: i64,
    pub amount: i64,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EpisodeUnlocked {
    pub user_id: i64,
    pub episode_id: i64,
}
