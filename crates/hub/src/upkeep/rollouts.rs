//! The read of the release host and the turns of the rollouts, only for a hub that keeps releases
//! (ROL-006, ROL-008, R-900).

use anima_hub::{
    fleet::rollout::running::{self, Rollouts},
    schema::Dependencies,
};
use tokio::task::JoinHandle;

/// Starts both, or nothing when `ANIMA_RELEASE_STORE` is unset.
pub fn spawn(dependencies: &Dependencies) -> Vec<JoinHandle<()>> {
    let config = &dependencies.config;
    let (Some(folder), Some(origin)) = (&config.release_store, &config.release_host) else {
        return Vec::new();
    };
    running::spawn(&Rollouts {
        db: dependencies.pool.clone(),
        bus: dependencies.bus.clone(),
        clock: dependencies.clock.clone(),
        folder: folder.clone(),
        origin: origin.clone(),
        file_turns: dependencies.file_turns.clone(),
    })
}
