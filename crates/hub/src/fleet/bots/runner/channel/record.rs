//! What the hub knows of its runner, and the state that `hubRunner` shows (K12 Section 12). Pure:
//! the channel writes each frame into the record and the read takes the time as a parameter.

use anima_runner_channel::{
    admission::{self, Admission, Need},
    message::{
        Egress, Program, ProgramVersion, RunState, Version,
        from_runner::{Ready, ReadyRun, State},
    },
};
use chrono::{DateTime, Utc};

use super::super::load::{self, Reported};

/// The state of the runner (K1 `HubRunnerState`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunnerState {
    /// `ANIMA_RUNNER_SOCKET` is empty: this hub has no runner.
    NotInstalled,
    /// No channel.
    Down,
    /// The runner speaks a different protocol (K12 Section 11).
    VersionMismatch,
    /// The runner found its route out unrestricted and takes no run (K12 Section 2.4).
    EgressOpen,
    /// The slice cannot hold a run (K12 Section 9).
    TooSmall,
    /// A channel, and the runner takes runs.
    Ready,
}

/// One program of the catalogue of the runner (K1 `HubRunnerProgram`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunnerProgram {
    pub program: Program,
    pub version: String,
    pub installed: bool,
}

/// What `hubRunner` shows: no sign-in, no path and no token.
#[derive(Clone, Debug, PartialEq)]
pub struct RunnerView {
    pub state: RunnerState,
    pub version: Option<String>,
    pub slots: u32,
    pub persistent_workspaces: bool,
    pub active_runs: u32,
    pub programs: Vec<RunnerProgram>,
    pub memory_mib: Option<u64>,
    pub processors: Option<f64>,
    pub seen_at: Option<DateTime<Utc>>,
    pub egress: Egress,
}

/// The connection of the channel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Connection {
    Down,
    Up,
    /// The last runner was refused for its protocol; it stays so until a runner is admitted.
    Mismatch,
}

/// The record of the runner. One per hub, behind a synchronous lock that no `await` holds.
#[derive(Debug)]
pub struct Record {
    installed: bool,
    need: Need,
    connection: Connection,
    version: Option<Version>,
    ready: Option<Ready>,
    seen_at: Option<DateTime<Utc>>,
}

impl Record {
    /// The record of a hub with a runner (`installed`) or without one.
    #[must_use]
    pub const fn new(installed: bool, need: Need) -> Self {
        Self {
            installed,
            need,
            connection: Connection::Down,
            version: None,
            ready: None,
            seen_at: None,
        }
    }

    /// A runner proved itself with this version.
    pub fn admitted(&mut self, version: Version, now: DateTime<Utc>) {
        self.connection = Connection::Up;
        self.version = Some(version);
        self.ready = None;
        self.seen_at = Some(now);
    }

    /// A runner of a different protocol was refused (K12 Section 11).
    pub fn mismatched(&mut self, version: Version, now: DateTime<Utc>) {
        self.connection = Connection::Mismatch;
        self.version = Some(version);
        self.ready = None;
        self.seen_at = Some(now);
    }

    /// The channel ended. A refused protocol stays visible until a runner is admitted.
    pub fn lost(&mut self) {
        if self.connection == Connection::Up {
            self.connection = Connection::Down;
        }
        self.ready = None;
    }

    /// A frame of the admitted runner arrived.
    pub const fn seen(&mut self, now: DateTime<Utc>) {
        self.seen_at = Some(now);
    }

    /// The runner sent `ready`.
    pub fn ready(&mut self, ready: Ready) {
        self.ready = Some(ready);
    }

    /// The runner installed a program, or found it present (K12 Section 6).
    pub fn installed(&mut self, installed: ProgramVersion) {
        if let Some(ready) = &mut self.ready {
            ready
                .installed
                .retain(|kept| kept.program != installed.program);
            ready.installed.push(installed);
        }
    }

    /// A ready frame is a snapshot. Track starts and finishes between surveys too.
    pub(super) fn reported(&mut self, state: &State) {
        let Some(ready) = &mut self.ready else { return };
        if state.state == RunState::Refused {
            ready.runs.retain(|item| item.run != state.run);
        } else if let Some(item) = ready.runs.iter_mut().find(|item| item.run == state.run) {
            item.state = state.state;
        } else {
            ready.runs.push(ReadyRun {
                run: state.run,
                state: state.state,
                last_sequence: 0,
            });
        }
    }

    pub(super) fn ended(&mut self, run: uuid::Uuid) {
        if let Some(ready) = &mut self.ready {
            ready.runs.retain(|item| item.run != run);
        }
    }

    /// The state of the runner now.
    #[must_use]
    pub fn state(&self) -> RunnerState {
        if !self.installed {
            return RunnerState::NotInstalled;
        }
        match (self.connection, &self.ready) {
            (Connection::Mismatch, _) => RunnerState::VersionMismatch,
            (Connection::Down, _) | (Connection::Up, None) => RunnerState::Down,
            (Connection::Up, Some(ready)) => {
                match admission::judge(ready.egress, ready.limits.as_ref(), ready.slots, self.need)
                {
                    Admission::Takes => RunnerState::Ready,
                    Admission::EgressOpen => RunnerState::EgressOpen,
                    Admission::TooSmall => RunnerState::TooSmall,
                }
            }
        }
    }

    /// Whether a bot on the hub needs `hubLoad` (K12 Section 9, THR-290): true unless the runner
    /// is up and its figures hold a run in each slot beside the hub.
    #[must_use]
    pub fn load_warning(&self) -> bool {
        let reported = match (self.installed, self.connection, &self.ready) {
            (true, Connection::Up, Some(ready)) => Some(Reported {
                limits: ready.limits.as_ref(),
                slots: ready.slots,
            }),
            _ => None,
        };
        load::warns(reported, self.need)
    }

    /// What `hubRunner` shows.
    #[must_use]
    pub fn view(&self) -> RunnerView {
        let ready = self.ready.as_ref();
        let limits = ready.and_then(|ready| ready.limits);
        RunnerView {
            state: self.state(),
            version: self
                .version
                .as_ref()
                .map(|version| version.as_str().to_owned()),
            slots: ready.map_or(0, |ready| ready.slots),
            persistent_workspaces: ready.is_some_and(|r| r.persistent_workspaces),
            active_runs: ready.map_or(0, |ready| {
                u32::try_from(ready.runs.len()).unwrap_or(u32::MAX)
            }),
            programs: ready.map_or_default(programs),
            memory_mib: limits.map(|limits| limits.memory_mib),
            processors: limits.map(|limits| limits.processors),
            seen_at: self.seen_at,
            egress: ready.map_or(Egress::Unknown, |ready| ready.egress),
        }
    }
}

/// Each program of the catalogue, installed when the runner installed that same version.
fn programs(ready: &Ready) -> Vec<RunnerProgram> {
    ready
        .catalogue
        .iter()
        .map(|entry| RunnerProgram {
            program: entry.program,
            version: entry.version.as_str().to_owned(),
            installed: ready.installed.contains(entry),
        })
        .collect()
}
