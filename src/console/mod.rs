mod inspire;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
    schedule
        .call(async || {
            let _ = crate::modules::points::expiry::expire_due_batches().await;
            let _ = crate::modules::points::expiry::warn_expiring_batches().await;
            Ok(())
        })
        .daily();
}
