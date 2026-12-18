//! The causes of the result of an item (K10 Section 7): `limit_disk`, `copy_not_possible`,
//! `step_failed`, `limit_seconds`, `nothing_kept` and `name_taken`. H175 proposes
//! `copy_unverified` and `restore_unverified`.

use super::engine::Stop;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cause {
    LimitDisk,
    CopyNotPossible,
    StepFailed,
    LimitSeconds,
    NothingKept,
    NameTaken,
    /// Proposed: the copy in `copies/` does not agree with `copies.json` before the restore.
    CopyUnverified,
    /// Proposed: the isolated destination does not agree with `copies.json` after the restore.
    RestoreUnverified,
}

/// The `outcome` of the result of an item with its `cause` (K10 Section 7): a refusal ends the
/// item before it changed anything; a failure ends it after it started to change something.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Succeeded,
    Refused(Cause),
    Failed(Cause),
}

impl Cause {
    /// The cause of a copy that stopped: a full disk during the copy is a failed step, as K10
    /// Section 6.4.6 says of each copy that fails.
    pub(crate) const fn of(stop: Stop) -> Self {
        match stop {
            Stop::Timeout => Self::LimitSeconds,
            Stop::NoSpace | Stop::Failed => Self::StepFailed,
        }
    }
}
