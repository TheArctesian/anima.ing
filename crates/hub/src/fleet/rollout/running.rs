//! The background work of the rollouts: the read of the release host every 4 hours (`reading`)
//! and the turn that moves each open rollout and starts the automatic one (`advance`).

pub(in crate::fleet::rollout) mod advance;
mod reading;

use std::{path::PathBuf, sync::Arc, time::Duration};

use sqlx::PgPool;
use tokio::{task::JoinHandle, time::MissedTickBehavior};

use super::release::{FileTurns, hub_release};
use crate::{clock::Clock, fleet::events::Bus};

/// The time between two reads of the release host (ROL-006).
pub const READ_EVERY: Duration = Duration::from_hours(4);

/// The time between two turns of the open rollouts.
pub const ADVANCE_EVERY: Duration = Duration::from_secs(30);

/// What the background work of the rollouts needs.
#[derive(Clone)]
pub struct Rollouts {
    pub db: PgPool,
    pub bus: Bus,
    pub clock: Arc<dyn Clock>,
    /// The folder of the kept releases (ROL-008).
    pub folder: PathBuf,
    /// The origin of the release host (ROL-006).
    pub origin: String,
    /// The turns of the file route, to see which machines get a file now (U11 review, F3).
    pub file_turns: FileTurns,
}

/// Starts the read of the release host, the first one now, and the turns of the rollouts.
#[must_use]
pub fn spawn(rollouts: &Rollouts) -> Vec<JoinHandle<()>> {
    let reading = rollouts.clone();
    let turning = rollouts.clone();
    vec![
        tokio::spawn(async move {
            let Ok(http) = reading::client() else {
                tracing::warn!(
                    job = "release_read",
                    fault = "http client",
                    "scheduled job failed"
                );
                return;
            };
            let mut ticks = tokio::time::interval(READ_EVERY);
            ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                ticks.tick().await;
                if let Err(error) = reading::read(&reading, &http).await {
                    let fault = error.fault();
                    tracing::warn!(job = "release_read", fault, "scheduled job failed");
                }
            }
        }),
        tokio::spawn(async move {
            let mut ticks = tokio::time::interval(ADVANCE_EVERY);
            ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
            loop {
                ticks.tick().await;
                let tick = advance::Tick {
                    now: turning.clock.now(),
                    hub_version: hub_release(),
                    sending: turning.file_turns.sending(),
                };
                if let Err(error) = advance::advance(&turning.db, &turning.bus, tick).await {
                    let fault = error.fault();
                    tracing::warn!(job = "rollout_advance", fault, "scheduled job failed");
                }
            }
        }),
    ]
}
