use std::sync::Arc;
use std::time::Duration;

use tokio::time::sleep;

use crate::vm_pool::VmPool;
use omni_common::types::Tier;

/// Background task: periodically sweep idle VMs and stop them.
pub async fn idle_reaper_loop(pool: Arc<VmPool>, check_interval: Duration) {
    loop {
        sleep(check_interval).await;
        let idle_vms = pool.idle_vms(Tier::Free.max_idle_duration()).await;
        for project_id in idle_vms {
            if let Err(e) = pool.stop_vm(&project_id).await {
                tracing::error!(%project_id, error = %e, "Failed to stop idle VM");
            }
        }
    }
}

/// Start the idle reaper as a background task.
pub async fn start_scheduler(pool: Arc<VmPool>) {
    let reaper = tokio::spawn(idle_reaper_loop(pool, Duration::from_secs(30)));
    if let Err(e) = reaper.await {
        tracing::error!("Idle reaper crashed: {}", e);
    }
}
