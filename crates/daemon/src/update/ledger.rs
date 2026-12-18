//! What the second unit keeps between replacements: the installed version and the previous one
//! (ROL-017), the tries of each version (ROL-032) and the result of the newest try (K8 Section 8.1).
//! Pure: the files are read and written by the callers.

use std::collections::BTreeMap;

use daemon_core::wire::{MAX_TRIES, TryCause, TryResult, UpdateTry};
use release_record::Version;
use serde::{Deserialize, Serialize};

/// The file names in the folder of the second unit. `installed.json` and `result.json` are
/// readable by the daemon (mode 0644), which reports them; `tries.json` too.
pub const INSTALLED_FILE: &str = "installed.json";
pub const RESULT_FILE: &str = "result.json";
pub const TRIES_FILE: &str = "tries.json";
/// The version of `anima-daemon.updater`, which only rises (ROL-015, ROL-031).
pub const UPDATER_FILE: &str = "updater.json";

/// The version of the program file and the previous version that the machine keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Installed {
    pub version: Version,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub previous: Option<Version>,
}

/// The tries of each version since the operator last asked (ROL-032).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Tries(BTreeMap<Version, u8>);

impl Tries {
    #[must_use]
    pub fn of(&self, version: Version) -> u8 {
        self.0.get(&version).copied().unwrap_or(0)
    }

    /// Whether the machine may try `version` now: after 2 tries it waits for "Try again".
    #[must_use]
    pub fn may_try(&self, version: Version, again: bool) -> bool {
        again || self.of(version) < MAX_TRIES
    }

    /// Counts one try of `version`, from 0 after "Try again", and gives the new count (1 or 2).
    pub fn count(&mut self, version: Version, again: bool) -> u8 {
        let before = if again { 0 } else { self.of(version) };
        let now = before.saturating_add(1).min(MAX_TRIES);
        self.0.insert(version, now);
        now
    }
}

/// The result of one try as the daemon reports it (`last`), with the time it ended, so the newest
/// of two results wins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Outcome {
    /// Seconds since the Unix epoch.
    pub at: i64,
    pub version: Version,
    pub result: TryResult,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<TryCause>,
    pub tries: u8,
}

impl Outcome {
    #[must_use]
    pub const fn installed(at: i64, version: Version, tries: u8) -> Self {
        Self {
            at,
            version,
            result: TryResult::Installed,
            cause: None,
            tries,
        }
    }

    #[must_use]
    pub const fn ended(
        at: i64,
        version: Version,
        (result, cause): (TryResult, TryCause),
        tries: u8,
    ) -> Self {
        Self {
            at,
            version,
            result,
            cause: Some(cause),
            tries,
        }
    }

    /// The `last` member of K8 Section 8.1.
    #[must_use]
    pub fn last(&self) -> UpdateTry {
        UpdateTry {
            version: self.version.to_string(),
            result: self.result,
            cause: self.cause,
            tries: self.tries.clamp(1, MAX_TRIES),
        }
    }
}

/// The newer of two outcomes; the first when both ended at the same second.
#[must_use]
pub fn newest(first: Option<Outcome>, second: Option<Outcome>) -> Option<Outcome> {
    match (first, second) {
        (Some(first), Some(second)) if second.at > first.at => Some(second),
        (Some(first), _) => Some(first),
        (None, second) => second,
    }
}

/// The K8 cause of a refusal of the release record crate (ROL-010 to ROL-013, ROL-041).
#[must_use]
pub const fn refused(refusal: release_record::Refusal) -> TryCause {
    use release_record::Refusal;
    match refusal {
        Refusal::RecordSignature => TryCause::RecordSignature,
        Refusal::RecordMismatch => TryCause::RecordMismatch,
        Refusal::FileMismatch => TryCause::FileMismatch,
        Refusal::LowerVersion => TryCause::LowerVersion,
        Refusal::NotReplaceable => TryCause::NotReplaceable,
    }
}

/// The K8 code of a cause, for the journal.
#[must_use]
pub const fn code(cause: TryCause) -> &'static str {
    match cause {
        TryCause::RecordSignature => "record_signature",
        TryCause::RecordMismatch => "record_mismatch",
        TryCause::FileMismatch => "file_mismatch",
        TryCause::LowerVersion => "lower_version",
        TryCause::NotReplaceable => "not_replaceable",
        TryCause::FetchFailed => "fetch_failed",
        TryCause::NoSpace => "no_space",
        TryCause::StartFailed => "start_failed",
        TryCause::NoCheck => "no_check",
        TryCause::Asked => "asked",
        TryCause::Failed => "failed",
    }
}
