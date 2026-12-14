//! A job of the work route (K10, `contracts/work-route.md`), which the contract calls an "item of work".

use chrono::{DateTime, Utc};
use daemon_core::model_work::names::Actor;
use daemon_core::wire::{
    Limits, Progress, StopReason, Switch, WorkArchitecture, WorkKind, WorkOs, WorkRepository,
    WorkResult, WorkState, WorkType,
};

use crate::ids::{DeviceId, JobId, ProjectId};

/// `Queued` is the hub's own; a machine reports the others, and `refused` requeues the job (K10 Sections 5 and 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum State {
    Queued,
    Claimed,
    Preparing,
    Running,
    Finishing,
    Done,
    Failed,
    Stopped,
}

impl State {
    pub(super) const ALL: [Self; 8] = [
        Self::Queued,
        Self::Claimed,
        Self::Preparing,
        Self::Running,
        Self::Finishing,
        Self::Done,
        Self::Failed,
        Self::Stopped,
    ];

    /// The state as the database and the logs spell it.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Queued => "queued",
            Self::Claimed => "claimed",
            Self::Preparing => "preparing",
            Self::Running => "running",
            Self::Finishing => "finishing",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
        }
    }

    pub(in crate::work) fn from_stored(text: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.as_str() == text)
    }

    #[must_use]
    pub const fn is_held(self) -> bool {
        matches!(
            self,
            Self::Claimed | Self::Preparing | Self::Running | Self::Finishing
        )
    }

    #[must_use]
    pub const fn is_final(self) -> bool {
        matches!(self, Self::Done | Self::Failed | Self::Stopped)
    }

    pub(super) const fn reported(state: WorkState) -> Option<Self> {
        match state {
            WorkState::Claimed => Some(Self::Claimed),
            WorkState::Preparing => Some(Self::Preparing),
            WorkState::Running => Some(Self::Running),
            WorkState::Finishing => Some(Self::Finishing),
            WorkState::Done => Some(Self::Done),
            WorkState::Failed => Some(Self::Failed),
            WorkState::Stopped => Some(Self::Stopped),
            WorkState::Refused => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NewJob {
    pub work_type: WorkType,
    pub kind: WorkKind,
    pub os: Option<WorkOs>,
    pub architecture: Option<WorkArchitecture>,
    pub project: Option<ProjectId>,
    pub target: Target,
    /// The object of the work type (K10 Section 6).
    pub parameters: serde_json::Value,
    /// The purposes of the secrets that the job needs; never a value.
    pub secrets: Vec<String>,
    pub limits: Limits,
    /// The one machine that may get the job; no different machine ever gets it (ROU-006).
    pub machine: Option<DeviceId>,
}

/// What a job works on: a repository (K10), the machine itself for host work, or the machine
/// itself for a model item, which names the actor that asked for it (K11 Sections 2 and 3).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Repository(WorkRepository),
    Host,
    Model { actor: Actor },
}

impl Target {
    /// The repository of build and runner work; none for host work and model items.
    #[must_use]
    pub const fn repository(&self) -> Option<&WorkRepository> {
        match self {
            Self::Repository(repository) => Some(repository),
            Self::Host | Self::Model { .. } => None,
        }
    }
}

impl NewJob {
    pub(super) fn bind_source_target(mut self) -> Result<Self, super::Error> {
        if self.work_type != WorkType::Build || self.parameters["recipe"] != "source_image_v1" {
            return Ok(self);
        }
        let secrets: Vec<_> = self.secrets.iter().map(String::as_str).collect();
        if !self.parameters.as_object().is_some_and(|parameters| {
            daemon_core::work::types::build_holds(parameters, &secrets, self.kind)
        }) {
            return Err(super::Error::Invalid(
                "the source-image parameters are invalid",
            ));
        }
        let architecture = match self.parameters["target"].as_str() {
            Some("linux-x86_64") => WorkArchitecture::X86_64,
            Some("linux-aarch64") => WorkArchitecture::Aarch64,
            _ => {
                return Err(super::Error::Invalid(
                    "the source-image target is unsupported",
                ));
            }
        };
        if self.kind != WorkKind::Container
            || self.os.is_some_and(|os| os != WorkOs::Linux)
            || self.architecture.is_some_and(|value| value != architecture)
        {
            return Err(super::Error::Invalid(
                "source-image placement must match its container target",
            ));
        }
        self.os = Some(WorkOs::Linux);
        self.architecture = Some(architecture);
        Ok(self)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Job {
    pub id: JobId,
    pub asked: NewJob,
    pub state: State,
    pub attempt: u32,
    /// Leases that ended with no report (BLD-006).
    pub lost: u8,
    pub holder: Option<DeviceId>,
    pub last_device: Option<DeviceId>,
    pub refused_by: Vec<DeviceId>,
    pub lease_ends_at: Option<DateTime<Utc>>,
    pub claimed_at: Option<DateTime<Utc>>,
    /// A stop that the hub tells the holder in its next answer.
    pub stop: Option<StopReason>,
    /// Why the job failed or stopped: a fixed code or a fixed sentence of the hub.
    pub reason: Option<String>,
    pub result: Option<WorkResult>,
    pub log_end: u64,
    /// The last progress of a running `model_pull` (K11 Section 3, PULL-007).
    pub progress: Option<Progress>,
    pub created_at: DateTime<Utc>,
    pub changed_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Machine {
    pub device: DeviceId,
    pub switch: Switch,
    pub unclean: bool,
    /// The switch in the hub (USE-004).
    pub off_by_operator: bool,
    /// The end of the hour with no work (K10 Section 11).
    pub off_until: Option<DateTime<Utc>>,
    /// The first claim with the switch on (USE-008).
    pub first_on_at: Option<DateTime<Utc>>,
    /// The operator excluded the machine: it gets only work that names it (ROU-006).
    pub excluded: bool,
}

impl Machine {
    #[must_use]
    pub fn held_off(&self, now: DateTime<Utc>) -> bool {
        super::placement::is_off(self, now)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    Refused,
    Lost,
}

impl Fault {
    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::Refused => "refused",
            Self::Lost => "lost",
        }
    }
}
