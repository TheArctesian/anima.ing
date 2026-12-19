//! The check of the new daemon after the bootstrap, with the limits of the second unit (ROL-029,
//! ROL-030): it passes when, in 3 minutes, the daemon of this start wrote the mark of its own
//! check (it started, and the hub accepted one push from it); it fails at the third failed start,
//! at a stop, or at the end of the 3 minutes. The decision reads only systemd and the mark, never
//! the new program. Pure: the time is a parameter (CQ-021).

use release_record::Version;

pub(crate) use crate::update::trial::{CHECK_MS, FAILED_STARTS};
use crate::update::trial::{Mark, is_invocation};

/// What systemd says of the daemon unit, and the mark of its check, at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Observation<'a> {
    /// `ActiveState` of the unit.
    pub state: &'a str,
    /// `InvocationID` of the unit: a new one at each start.
    pub invocation: &'a str,
    /// `NRestarts` of the unit: the starts by `Restart=` since the last start that was asked for.
    pub restarts: u32,
    /// The mark file, when it read as one mark.
    pub mark: Option<&'a Mark>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Waiting,
    Passed,
    Failed(Failure),
}

/// Why the new daemon did not pass its check: fixed causes, as K8 Section 8.1 names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Failure {
    #[error("start_failed: the new daemon did not stay running ({FAILED_STARTS} failed starts)")]
    StartFailed,
    #[error("no_check: the new daemon did not pass its check in 3 minutes")]
    NoCheck,
    #[error("stopped: the new daemon unit stopped during its check")]
    Stopped,
}

/// One check of one version, from its start.
#[derive(Clone, Debug)]
pub struct Check {
    version: Version,
    started_ms: u64,
    first_restarts: Option<u32>,
}

impl Check {
    #[must_use]
    pub fn new(version: Version, started_ms: u64) -> Self {
        Self {
            version,
            started_ms,
            first_restarts: None,
        }
    }

    /// The verdict at `now_ms` for what systemd shows.
    pub fn observe(&mut self, now_ms: u64, seen: Observation<'_>) -> Verdict {
        let first = *self.first_restarts.get_or_insert(seen.restarts);
        if seen.restarts.saturating_sub(first) >= FAILED_STARTS {
            return Verdict::Failed(Failure::StartFailed);
        }
        match seen.state {
            "active" if self.marked(seen) => return Verdict::Passed,
            // `activating` is also the wait of `Restart=` before the next start.
            "active" | "activating" | "deactivating" | "reloading" => {}
            _ => return Verdict::Failed(Failure::Stopped),
        }
        if now_ms.saturating_sub(self.started_ms) >= CHECK_MS {
            Verdict::Failed(Failure::NoCheck)
        } else {
            Verdict::Waiting
        }
    }

    fn marked(&self, seen: Observation<'_>) -> bool {
        is_invocation(seen.invocation)
            && seen.mark.is_some_and(|mark| {
                mark.version == self.version && mark.invocation == seen.invocation
            })
    }
}
