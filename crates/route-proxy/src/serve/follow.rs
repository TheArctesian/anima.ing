//! The proxy follows the table of the hub: it reads the table again after a short pause, so a new
//! route serves, and a withdrawn one stops, within about a second. A long table takes longer to
//! read, so its pause is longer: the reads take a small part of the time whatever their size.

use std::{sync::Arc, time::Duration};

use tokio::time::{Instant, sleep};

use super::Proxy;
use crate::hub::Hub;

const SHORTEST_PAUSE: Duration = Duration::from_secs(1);
const LONGEST_PAUSE: Duration = Duration::from_secs(60);
/// The pause is at least this many times what the read took.
const PAUSE_FOR_READ: u32 = 50;
/// The pause after a read that failed, so that a hub that is away does not fill the log.
const PAUSE_AFTER_FAILURE: Duration = Duration::from_secs(10);
/// How often the hub gets the counts, and a port that could not be bound is tried again.
const REPORT: Duration = Duration::from_secs(60);

/// The pause after a read of the table that took `read`.
#[must_use]
pub fn pause_after(read: Duration) -> Duration {
    read.saturating_mul(PAUSE_FOR_READ)
        .clamp(SHORTEST_PAUSE, LONGEST_PAUSE)
}

/// Reads the table once; returns whether it changed, and the pause before the next read.
async fn read<H: Hub>(proxy: &Proxy<H>) -> (bool, Duration) {
    let from = Instant::now();
    match proxy.refresh().await {
        Ok(refreshed) => (refreshed.changed, pause_after(from.elapsed())),
        Err(error) => {
            tracing::warn!(error = %error, "the table of the hub was not read");
            (false, PAUSE_AFTER_FAILURE)
        }
    }
}

/// Follows the table until the task is stopped.
pub async fn follow<H: Hub>(proxy: Arc<Proxy<H>>) -> ! {
    let mut reported: Option<Instant> = None;
    loop {
        let (changed, pause) = read(&proxy).await;
        let due = reported.is_none_or(|at| at.elapsed() >= REPORT);
        if changed || due {
            proxy.keep_streams().await;
        }
        if due {
            proxy.report().await;
            reported = Some(Instant::now());
        }
        sleep(pause).await;
    }
}
