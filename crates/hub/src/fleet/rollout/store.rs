//! The only SQL of the schema `rollout` (K2 0940), and of the table of compatible migrations
//! beside the ledger of migrations (K2 3303).

mod compatible_migrations;
mod machines;
mod releases;
mod rollouts;
mod setting;

pub use compatible_migrations::{compatible_of, migrate};
pub use machines::{
    Arrival, Recorded, ask_again, hold, machine, machine_in, machines, machines_of, record,
    spend_again, told,
};
pub use releases::{Held, held, needed, replace};
pub use rollouts::{
    Begun, Mark, Opening, Recorded as RecordedRollout, StepMark, begin, by_id, ever_started, mark,
    mark_step, newest,
};
pub use setting::{Automatically, Fault, HostRead, Setting, read, write, write_read};

use super::model::Cause;

/// The text of a cause in `rollout.machines.last_cause`, the codes of K8 Section 8.1.
pub(super) const fn cause_text(cause: Cause) -> &'static str {
    match cause {
        Cause::RecordSignature => "record_signature",
        Cause::RecordMismatch => "record_mismatch",
        Cause::FileMismatch => "file_mismatch",
        Cause::LowerVersion => "lower_version",
        Cause::NotReplaceable => "not_replaceable",
        Cause::FetchFailed => "fetch_failed",
        Cause::NoSpace => "no_space",
        Cause::StartFailed => "start_failed",
        Cause::NoCheck => "no_check",
        Cause::Asked => "asked",
        Cause::Failed => "failed",
    }
}

/// The cause of a stored text; `Failed` for each text that this hub does not know.
pub(super) fn cause_of(text: &str) -> Cause {
    [
        Cause::RecordSignature,
        Cause::RecordMismatch,
        Cause::FileMismatch,
        Cause::LowerVersion,
        Cause::NotReplaceable,
        Cause::FetchFailed,
        Cause::NoSpace,
        Cause::StartFailed,
        Cause::NoCheck,
        Cause::Asked,
    ]
    .into_iter()
    .find(|cause| cause_text(*cause) == text)
    .unwrap_or(Cause::Failed)
}
