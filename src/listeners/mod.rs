use crate::events::{EpisodeUnlocked, PointsCredited};

pub async fn on_points_credited(event: PointsCredited) {
    let key = format!("wallet:{}", event.user_id);
    let _ = laravel::cache::forget(&key).await;
    tracing::info!(
        user_id = event.user_id,
        wallet_id = event.wallet_id,
        amount = event.amount,
        reason = %event.reason,
        "PointsCredited event handled"
    );
}

pub async fn on_episode_unlocked(event: EpisodeUnlocked) {
    let key = format!("wallet:{}", event.user_id);
    let _ = laravel::cache::forget(&key).await;
    tracing::info!(
        user_id = event.user_id,
        episode_id = event.episode_id,
        "EpisodeUnlocked event handled"
    );
}
