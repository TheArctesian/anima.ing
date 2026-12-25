//! One install at a time, stopped when the app exits, so no daemon run outlives the app (MET-019).

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use super::error::DaemonError;

const STOP_PATIENCE: Duration = Duration::from_secs(2);
const POLL: Duration = Duration::from_millis(10);

#[derive(Debug, Default)]
pub struct Installing {
    busy: Arc<AtomicBool>,
    /// The setup of hosting has a claim of its own: its password window and an install of Docker
    /// can take 40 minutes, and it changes nothing of the daemon.
    hosting: Arc<AtomicBool>,
    stop: Arc<AtomicBool>,
}

#[derive(Debug)]
pub struct Claim {
    busy: Arc<AtomicBool>,
    pub stop: Arc<AtomicBool>,
}

impl Installing {
    /// # Errors
    /// [`DaemonError::Busy`] while another install holds it.
    pub fn claim(&self) -> Result<Claim, DaemonError> {
        self.take(&self.busy)
    }

    /// The claim of the setup of hosting. It starts from the daemon's copy, so not during an install.
    ///
    /// # Errors
    /// [`DaemonError::Busy`] while an install or another setup of hosting runs.
    #[cfg(unix)]
    pub fn claim_hosting(&self) -> Result<Claim, DaemonError> {
        let _free = self.claim()?;
        self.take(&self.hosting)
    }

    fn take(&self, busy: &Arc<AtomicBool>) -> Result<Claim, DaemonError> {
        busy.compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .map(|_| Claim {
                busy: Arc::clone(busy),
                stop: Arc::clone(&self.stop),
            })
            .map_err(|_| DaemonError::Busy)
    }

    /// Whether an install or a setup of hosting runs now; the exit stops it (UPD-013).
    pub fn busy(&self) -> bool {
        self.busy.load(Ordering::Acquire) || self.hosting.load(Ordering::Acquire)
    }

    pub fn stop(&self) {
        self.stop.store(true, Ordering::Release);
        let end = Instant::now() + STOP_PATIENCE;
        while self.busy() && Instant::now() < end {
            thread::sleep(POLL);
        }
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        self.busy.store(false, Ordering::Release);
    }
}
