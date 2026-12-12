//! What the holder of a job does after each answer of the hub (K10 Sections 7 and 11), when it ends
//! a job that cannot reach the hub (SF-005), and the result that it reports. Time is a parameter.

use std::time::Duration;

use crate::wire::{Cleanup, WorkResult, WorkState, WorkType};

use super::socket::{Cleaned, Ending};

/// A report extends the lease to this time from the report (BLD-005).
pub const LEASE: Duration = Duration::from_secs(90);

/// The holder reports at least this often (BLD-005, BLD-010).
pub const REPORT_EVERY: Duration = Duration::from_secs(15);

/// The answer of the hub to one report, as the holder reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answered {
    /// 200; `stop` when `Reported` holds a stop.
    Reported { stop: bool },
    /// `409 NOT_HOLDER`.
    NotHolder,
    /// `401 TOKEN_REFUSED`, `403 WRONG_DEVICE` or `403 WORK_OFF`: no longer permitted to hold it.
    Refused,
    /// No answer, or `503 UNAVAILABLE`.
    Unreachable,
    /// `400 MALFORMED` or `413 TOO_LARGE`: the next report sends the state again.
    Malformed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    Go,
    /// End the job; `report` is false when the hub will take no later report of the attempt.
    Stop {
        report: bool,
    },
    /// End the job, and report `failed` with `orphan` when the hub answers again.
    Orphan,
}

/// `unreached` is the time since the last report that the hub accepted, on a clock that does not go
/// back. A `build` ends at the end of its lease, so two machines never run one; a `runner` goes on
/// for `orphan`, as GitHub gave its job to this runner only (SF-005).
#[must_use]
pub fn next(
    work_type: WorkType,
    answered: Answered,
    unreached: Duration,
    orphan: Duration,
) -> Next {
    match answered {
        Answered::Reported { stop: true } => Next::Stop { report: true },
        Answered::Reported { stop: false } => Next::Go,
        Answered::NotHolder | Answered::Refused => Next::Stop { report: false },
        // A refused report is not an accepted one: the lease runs out as when the hub is away.
        Answered::Unreachable | Answered::Malformed => {
            let limit = if work_type == WorkType::Runner {
                orphan
            } else {
                LEASE
            };
            if unreached >= limit {
                Next::Orphan
            } else {
                Next::Go
            }
        }
    }
}

/// Why the holder, not the job program, ended a job.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// The job program ended it.
    Ran,
    /// The hub told a stop.
    StopTold,
    /// The hub could not be reached for too long.
    Orphan,
    /// The hub refused the secret, or its answer was lost (Section 8).
    SecretFailed,
}

/// The final state and the result of K10 Section 7: fixed codes and numbers, never text of a job.
#[must_use]
pub fn result(
    ending: Ending,
    held: Held,
    cleaned: Cleaned,
    seconds: u64,
) -> (WorkState, WorkResult) {
    let (state, outcome, cause) = match (held, ending) {
        (Held::StopTold, _) | (Held::Ran, Ending::Stopped) => (WorkState::Stopped, "stopped", None),
        (Held::Orphan, _) => (WorkState::Failed, "failed", Some("orphan")),
        (Held::SecretFailed, _) => (WorkState::Failed, "failed", Some("secret_failed")),
        (Held::Ran, Ending::Succeeded) => (WorkState::Done, "succeeded", None),
        (Held::Ran, Ending::Idle) => (WorkState::Done, "idle", None),
        (Held::Ran, failed) => (WorkState::Failed, "failed", Some(cause_of(failed))),
    };
    let result = WorkResult {
        outcome: outcome.to_owned(),
        cause: cause.map(str::to_owned),
        seconds,
        cleanup: Cleanup {
            isolation: cleaned.isolation.as_str().to_owned(),
            checkout: cleaned.checkout.as_str().to_owned(),
            secrets: cleaned.secrets.as_str().to_owned(),
            keychain: "none".to_owned(),
        },
        model: None,
        health: None,
        removed: None,
        data_not_restored: None,
        admission: None,
    };
    (state, result)
}

const fn cause_of(ending: Ending) -> &'static str {
    match ending {
        Ending::ProgramMismatch => "program_mismatch",
        Ending::LimitSeconds => "limit_seconds",
        Ending::LimitMemory => "limit_memory",
        Ending::LimitDisk => "limit_disk",
        Ending::IsolationFailed => "isolation_failed",
        Ending::Succeeded | Ending::Idle | Ending::Stopped | Ending::StepFailed => "step_failed",
    }
}
