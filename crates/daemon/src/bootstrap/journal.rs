//! The journal of the bootstrap: what it changed, so that a second run finishes or undoes the
//! first, and the decision of a run from the journal and the installation it finds. Pure: the
//! caller reads and writes the file (mode 0600, in the bootstrap's own folder).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::legacy::{Found, Refusal};

/// The step that the bootstrap reached, written before the step begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// The legacy unit is kept and the new files are being written.
    Installing,
    /// The new daemon runs and is in its check.
    Checking,
    /// The new daemon passed its check; the legacy program stays in its place.
    Kept,
    /// The legacy installation is back.
    RolledBack,
}

/// What a rollback must undo. `made_*` is true for a folder that did not exist before.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Journal {
    pub phase: Phase,
    /// The version of the release that the bootstrap installs.
    pub version: String,
    /// The program of the legacy unit, which a rollback starts again.
    pub legacy_program: PathBuf,
    pub made_programs: bool,
    pub made_update_units: bool,
    pub made_update_state: bool,
    /// The copy of the legacy unit that this run wrote before this journal, which a rollback puts
    /// back as it was.
    pub legacy_unit: KeptUnit,
}

/// The legacy daemon unit as this run found it: the SHA-256 of its copy, its mode, its owner and
/// whether it was enabled. A rollback refuses a copy with another SHA-256 (S4 of the U28 review).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeptUnit {
    pub sha256: String,
    pub mode: u32,
    pub uid: u32,
    pub gid: u32,
    pub enabled: bool,
}

/// What a run of the bootstrap does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Install the layout of the second unit and check the new daemon.
    Begin {
        legacy_program: PathBuf,
    },
    /// A run before stopped after it changed the machine: put the legacy installation back first,
    /// then look again.
    RollBackFirst,
    /// The second unit is installed: nothing changes.
    AlreadyDone,
    Refuse(Refusal),
}

/// The decision for a machine with `journal` (none before the first run) that shows `found`.
#[must_use]
pub fn decide(journal: Option<&Journal>, found: &Found, paths_current: &std::path::Path) -> Action {
    if journal.is_some_and(|journal| matches!(journal.phase, Phase::Installing | Phase::Checking)) {
        return Action::RollBackFirst;
    }
    match found {
        Found::Bootstrapped => Action::AlreadyDone,
        Found::Legacy { program } => Action::Begin {
            legacy_program: program.clone(),
        },
        Found::Partial => Action::Refuse(Refusal::Partial(paths_current.to_owned())),
        Found::Refused(refusal) => Action::Refuse(refusal.clone()),
    }
}

/// The text of a journal file; `None` for a file that does not read, which the caller refuses:
/// a journal that does not read is never taken for "no journal".
#[must_use]
pub fn parse(bytes: &[u8]) -> Option<Journal> {
    serde_json::from_slice(bytes).ok()
}

#[must_use]
pub fn render(journal: &Journal) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(journal).unwrap_or_default();
    bytes.push(b'\n');
    bytes
}
