//! The bodies of the work route (K10); no job holds a command, an argument, a path, an address, an image name or an environment variable.
//! No body holds a secret but the answer to a secret request, which this file does not type.

mod follow;
mod hosting;
pub use anima_applications_wire::configuration as application_configuration;
pub use follow::{ContainerFollow, report as container_follow};
pub use hosting::{
    ADMISSION_HUB_SECONDS, ADMISSION_LOCAL_SECONDS, ADMISSION_PARAMETER_BYTES,
    ADMISSION_QUEUE_SECONDS, ADMISSION_REPORT_SECONDS, ADMISSION_WORK_SECONDS, AdmissionPort,
    AdoptedApply, AdoptedVerb, ApplicationAdmission, ApplicationAdmissionPassed, ApplicationApply,
    ApplicationBack, ApplicationHealth, ApplicationRemove, COMPOSE_FILE, CatalogueOverrideApply,
    ContainerAction, ContainerVerb, DockerPrune, ENVIRONMENT_FILE, Freed, HostWork,
    OFFER_AGE_SECONDS, OVERRIDE_APPLY_SECONDS, PruneMember, Removed,
};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::times;

mod claim;
mod model;

pub use claim::{Claim, Free, Held, PublicPort, Switch, WorkArchitecture, WorkOs};
pub use model::{
    CopyOutcome, FileHash, FoundEntry, LoadEntry, ModelOutcome, ModelState, Progress, ServerLoads,
};

/// The most bytes of the log part of one report (K10 Section 7).
pub const MAX_LOG_PART_BYTES: usize = 64 * 1024;

/// A type this program does not know reads as [`WorkType::Unknown`], and the daemon refuses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkType {
    Build,
    Runner,
    ContainerAction,
    /// K10 Section 6.4.11. Raw lines use the private signed follow report.
    ContainerFollow,
    ApplicationApply,
    /// H75, K10 Section 6.4.15.
    ApplicationAdmission,
    /// H75, K10 Section 6.4.15.
    CatalogueOverrideApply,
    /// K10 Section 6.4.9.
    ApplicationBack,
    /// K10 Section 6.4.8.
    ApplicationRemove,
    /// K10 Section 6.4.10.
    DockerPrune,
    /// K10 Section 6.4.7: a Compose project that the owner adopted at the machine.
    AdoptedApply,
    /// The model work types (`contracts/compute/model-work.md` Section 2) have the kind [`WorkKind::Model`].
    ModelReport,
    RuntimeInstall,
    ModelPull,
    CopyDelete,
    /// A found model used where it is (Section 2.3, R-444).
    CopyAdopt,
    ServerStart,
    ServerStop,
    ModelLoad,
    ModelUnload,
    ModelMeasure,
    /// The idle time and the pin of a copy (Section 11.1).
    ModelKeep,
    ModelDrain,
    #[serde(other)]
    Unknown,
}

/// The twelve model work types, in the order of the table of the model work contract.
pub const MODEL_TYPES: [WorkType; 12] = [
    WorkType::ModelReport,
    WorkType::RuntimeInstall,
    WorkType::ModelPull,
    WorkType::CopyDelete,
    WorkType::CopyAdopt,
    WorkType::ServerStart,
    WorkType::ServerStop,
    WorkType::ModelLoad,
    WorkType::ModelUnload,
    WorkType::ModelMeasure,
    WorkType::ModelKeep,
    WorkType::ModelDrain,
];

impl WorkType {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Build => "build",
            Self::Runner => "runner",
            Self::ContainerAction => "container_action",
            Self::ContainerFollow => "container_follow",
            Self::ApplicationApply => "application_apply",
            Self::ApplicationAdmission => "application_admission",
            Self::CatalogueOverrideApply => "catalogue_override_apply",
            Self::ApplicationBack => "application_back",
            Self::ApplicationRemove => "application_remove",
            Self::DockerPrune => "docker_prune",
            Self::AdoptedApply => "adopted_apply",
            Self::ModelReport => "model_report",
            Self::RuntimeInstall => "runtime_install",
            Self::ModelPull => "model_pull",
            Self::CopyDelete => "copy_delete",
            Self::CopyAdopt => "copy_adopt",
            Self::ServerStart => "server_start",
            Self::ServerStop => "server_stop",
            Self::ModelLoad => "model_load",
            Self::ModelUnload => "model_unload",
            Self::ModelMeasure => "model_measure",
            Self::ModelKeep => "model_keep",
            Self::ModelDrain => "model_drain",
            Self::Unknown => "unknown",
        }
    }

    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        [
            Self::Build,
            Self::Runner,
            Self::ContainerAction,
            Self::ContainerFollow,
            Self::ApplicationApply,
            Self::ApplicationAdmission,
            Self::CatalogueOverrideApply,
            Self::ApplicationBack,
            Self::ApplicationRemove,
            Self::DockerPrune,
            Self::AdoptedApply,
        ]
        .into_iter()
        .chain(MODEL_TYPES)
        .find(|kind| kind.as_str() == text)
    }

    #[must_use]
    pub const fn is_catalogue_override(self) -> bool {
        matches!(
            self,
            Self::ApplicationAdmission | Self::CatalogueOverrideApply
        )
    }

    #[must_use]
    pub fn is_model(self) -> bool {
        MODEL_TYPES.contains(&self)
    }
}

/// How a job is isolated on its machine (K10 Section 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkKind {
    Container,
    Native,
    /// The applications owner takes the item without job isolation.
    Host,
    /// The daemon does the steps itself; no job code runs (model work, Section 1).
    Model,
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lease {
    #[serde(with = "times")]
    pub until: DateTime<Utc>,
}

/// The machine uses the lower of each limit and its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Limits {
    pub seconds: u64,
    pub idle_seconds: u64,
    pub memory_bytes: u64,
    pub disk_bytes: u64,
    pub orphan_seconds: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkRepository {
    pub forge: String,
    pub owner: String,
    pub name: String,
}

/// The answer to a claim that gets a job: the `Item` of K10 Section 4.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WorkJob {
    pub id: Uuid,
    #[serde(rename = "type")]
    pub work_type: WorkType,
    pub kind: WorkKind,
    pub attempt: u32,
    pub lease: Lease,
    pub limits: Limits,
    pub project: Option<Uuid>,
    pub repository: WorkRepository,
    /// The purposes of the secrets that the job needs, never a value.
    pub secrets: Vec<String>,
    /// The object of the work type (K10 Section 6).
    pub parameters: serde_json::Value,
}

/// The state of an attempt, as a machine reports it (K10 Section 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkState {
    Claimed,
    Preparing,
    Running,
    Finishing,
    Done,
    Failed,
    Stopped,
    Refused,
}

impl WorkState {
    /// Whether a report may change an item from `self` to `to` (K10 Section 7): the diagram of the
    /// states, or the same state again. A refusal is final only from `claimed`.
    #[must_use]
    pub const fn may_become(self, to: Self) -> bool {
        use WorkState::{Claimed, Done, Failed, Finishing, Preparing, Refused, Running, Stopped};
        matches!(
            (self, to),
            (Claimed, Claimed | Preparing | Refused)
                | (Preparing, Preparing | Running)
                | (Running, Running | Finishing)
                | (Finishing, Finishing | Done)
                | (Preparing | Running | Finishing, Failed | Stopped)
        )
    }

    #[must_use]
    pub const fn is_final(self) -> bool {
        matches!(
            self,
            Self::Done | Self::Failed | Self::Stopped | Self::Refused
        )
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Claimed => "claimed",
            Self::Preparing => "preparing",
            Self::Running => "running",
            Self::Finishing => "finishing",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
            Self::Refused => "refused",
        }
    }
}

/// The next part of the log of a job: `from` is the count of bytes before it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LogPart {
    pub from: u64,
    pub text: String,
}

/// What a machine deleted at the end of a job. Each member is `deleted`, `failed` or `none`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cleanup {
    pub isolation: String,
    pub checkout: String,
    pub secrets: String,
    pub keychain: String,
}

/// The result of an attempt that ended: fixed codes and numbers, never text from the job.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkResult {
    pub outcome: String,
    pub cause: Option<String>,
    pub seconds: u64,
    pub cleanup: Cleanup,
    /// The copy that a model item changed, or the model state of `model_report` (K11 Sections 3
    /// and 8); only for the kind `model`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<ModelOutcome>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub health: Option<ApplicationHealth>,
    /// What an `application_remove` took away (K10 Section 7); only for that type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed: Option<Removed>,
    /// True when an `application_back` did not bring back the data of a volume (K10 Section 7);
    /// only for that type.
    #[serde(
        rename = "dataNotRestored",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub data_not_restored: Option<bool>,
    /// The exact paired passing H75 probe. Keep this proof in protected custody.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub admission: Option<ApplicationAdmissionPassed>,
}

/// `POST /work/v1/report` (K10 Section 7).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkReport {
    pub id: Uuid,
    pub attempt: u32,
    pub state: WorkState,
    #[serde(default)]
    pub log: Option<LogPart>,
    #[serde(default)]
    pub result: Option<WorkResult>,
    /// Only in a report of a running `model_pull` (K11 Section 3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub progress: Option<Progress>,
}

/// Why the hub tells a machine to stop a job (K10 Section 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    Operator,
    RunnersOff,
    Update,
    Superseded,
    Expired,
}

impl StopReason {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Operator => "operator",
            Self::RunnersOff => "runners_off",
            Self::Update => "update",
            Self::Superseded => "superseded",
            Self::Expired => "expired",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopOrder {
    pub reason: StopReason,
}

/// The answer to a report; `log_end` is the end of the log that the hub holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reported {
    pub lease: Lease,
    pub stop: Option<StopOrder>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log_end: Option<u64>,
}

/// `POST /work/v1/secret` (K10 Section 8). The answer holds a value and has no type here.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SecretRequest {
    pub id: Uuid,
    pub attempt: u32,
    pub purpose: String,
}
