//! The reading of the `update` member of an accepted batch into the facts of the rules (K8 Section 8.1).
//! The batch was checked before (a member that breaks Section 8.1 makes it `MALFORMED`), so this reads
//! only what the rules can use: a version text that is not `MAJOR.MINOR.PATCH` names no release.

use daemon_core::wire::{BatchUpdate, Switch, TryCause, TryResult, UpdateTry};

use super::model::{Cause, Outcome, Said, Target, Try};

/// The target of a release, from the text of K8 Section 8.1; `None` for each text that this hub
/// does not know, which K8 reads as "no release for this machine".
#[must_use]
pub fn target_named(text: &str) -> Option<Target> {
    match text {
        "linux-x86_64" => Some(Target::LinuxX8664),
        "darwin-universal" => Some(Target::DarwinUniversal),
        _ => None,
    }
}

pub(super) const fn cause(code: TryCause) -> Cause {
    match code {
        TryCause::RecordSignature => Cause::RecordSignature,
        TryCause::RecordMismatch => Cause::RecordMismatch,
        TryCause::FileMismatch => Cause::FileMismatch,
        TryCause::LowerVersion => Cause::LowerVersion,
        TryCause::NotReplaceable => Cause::NotReplaceable,
        TryCause::FetchFailed => Cause::FetchFailed,
        TryCause::NoSpace => Cause::NoSpace,
        TryCause::StartFailed => Cause::StartFailed,
        TryCause::NoCheck => Cause::NoCheck,
        TryCause::Asked => Cause::Asked,
        TryCause::Failed => Cause::Failed,
    }
}

/// `None` for a try whose version names no release: the rules then see no try of a release.
fn tried(last: &UpdateTry) -> Option<Try> {
    let code = last.cause.map_or(Cause::Failed, cause);
    let outcome = match last.result {
        TryResult::Installed => Outcome::Installed,
        TryResult::RolledBack => Outcome::RolledBack(code),
        TryResult::Refused => Outcome::Refused(code),
    };
    Some(Try {
        version: last.version.parse().ok()?,
        outcome,
        tries: last.tries,
    })
}

/// What the daemon said about its own update in one accepted batch.
#[must_use]
pub fn said(update: &BatchUpdate) -> Said {
    Said {
        target: target_named(&update.target),
        switch_on: update.switch == Switch::On,
        previous: update
            .previous
            .as_deref()
            .and_then(|text| text.parse().ok()),
        busy: update.busy,
        last: update.last.as_ref().and_then(tried),
    }
}
