//! The `machineCheck` member of a `Batch`: the newest "Check this machine" of Anima OS, as the
//! daemon reads it from `anima-osd check --states` (K8 Section 4; R-NEW-machinecheck; AOS-048). It
//! holds the identifier and the state of each check and one time, never a reason, a name, an
//! address, a path or other text from the device. Each word is one of a fixed list, so a text that
//! this side does not know becomes `unknown` and goes no further.

#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use super::{Batch, Updater, is_time};

/// The most entries of `checks`.
const MOST_CHECKS: usize = 32;

/// The `machineCheck` member.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchMachineCheck {
    /// When the device made the checks, in unix seconds by its clock.
    pub checked_at: i64,
    pub checks: Vec<MachineCheck>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MachineCheck {
    pub id: MachineCheckId,
    pub state: MachineCheckState,
}

/// The stable identifier of a check (`os/control-contract.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MachineCheckId {
    #[serde(rename = "os.docker")]
    Docker,
    #[serde(rename = "os.disk")]
    Disk,
    #[serde(rename = "os.memory")]
    Memory,
    #[serde(rename = "os.network")]
    Network,
    #[serde(rename = "os.private-link")]
    PrivateLink,
    #[serde(rename = "os.updates")]
    Updates,
    #[serde(rename = "os.workspace-image")]
    WorkspaceImage,
    #[serde(rename = "os.agent-sign-in")]
    AgentSignIn,
    #[serde(rename = "os.clock")]
    Clock,
    #[serde(rename = "os.watchdog")]
    Watchdog,
    /// Each identifier that this side does not know.
    #[serde(rename = "unknown", other)]
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MachineCheckState {
    Ok,
    Problem,
    CouldNotCheck,
    /// Each state that this side does not know. It is never healthy.
    #[serde(other)]
    Unknown,
}

impl BatchMachineCheck {
    /// Whether the member keeps K8 Section 4: a valid time, 1 to 32 checks, and no known
    /// identifier twice.
    #[must_use]
    pub fn fits(&self) -> bool {
        is_time(self.checked_at)
            && (1..=MOST_CHECKS).contains(&self.checks.len())
            && self.checks.iter().enumerate().all(|(index, check)| {
                check.id == MachineCheckId::Unknown
                    || self.checks[..index]
                        .iter()
                        .all(|before| before.id != check.id)
            })
    }

    /// The member as the hub keeps it: a check that it does not know has no known state, and all
    /// of them are one entry at the end.
    #[must_use]
    pub fn accepted(mut self) -> Self {
        let sent = self.checks.len();
        self.checks
            .retain(|check| check.id != MachineCheckId::Unknown);
        if self.checks.len() < sent {
            self.checks.push(MachineCheck {
                id: MachineCheckId::Unknown,
                state: MachineCheckState::Unknown,
            });
        }
        self
    }
}

impl Batch {
    /// No `machineCheck`, or one that keeps K8 Section 4 in a batch whose `daemonBuild.updater` is
    /// `anima_os`: from each other daemon the member makes the batch `MALFORMED`.
    pub(super) fn machine_check_fits(&self) -> bool {
        self.machine_check.as_ref().is_none_or(|report| {
            self.daemon_build
                .as_ref()
                .is_some_and(|build| build.updater == Updater::AnimaOs)
                && report.fits()
        })
    }
}
