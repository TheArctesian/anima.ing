//! Container work on one machine, outside the daemon's job isolation.

mod overrides;
pub use overrides::{
    ADMISSION_HUB_SECONDS, ADMISSION_LOCAL_SECONDS, ADMISSION_PARAMETER_BYTES,
    ADMISSION_QUEUE_SECONDS, ADMISSION_REPORT_SECONDS, ADMISSION_WORK_SECONDS, AdmissionPort,
    ApplicationAdmission, ApplicationAdmissionPassed, CatalogueOverrideApply, OFFER_AGE_SECONDS,
    OVERRIDE_APPLY_SECONDS,
};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Lease, Limits, WorkKind, WorkType};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ContainerVerb {
    Start,
    Stop,
    Restart,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ContainerAction {
    pub container: String,
    pub action: ContainerVerb,
}

impl ContainerAction {
    /// K10 takes the full Docker ID, in canonical hexadecimal form.
    #[must_use]
    pub fn full_id(&self) -> bool {
        self.container.len() == 64
            && self
                .container
                .bytes()
                .all(|byte| byte.is_ascii_digit() || matches!(byte, b'a'..=b'f'))
    }
}

pub const COMPOSE_FILE: &str = "compose_file";
pub const ENVIRONMENT_FILE: &str = "environment_file";

/// K10 bound inputs of one managed Compose deployment.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ApplicationApply {
    pub application: Uuid,
    pub file_sha256: String,
    pub environment_sha256: Option<String>,
    pub pull: bool,
    pub keep: u8,
}

/// K10 Section 6.4.9: bring one application that Anima installed back to its kept version.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationBack {
    pub application: Uuid,
    /// Also copy the data of the kept version back (version 0.6, task H61); a missing `data` is
    /// false. No daemon of this version says that it can, so the hub never sets it.
    #[serde(default)]
    pub data: bool,
}

/// K10 Section 6.4.8: remove one application that Anima installed.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ApplicationRemove {
    pub application: Uuid,
    pub volumes: bool,
    pub images: bool,
}

/// One member of `what` of `docker_prune` (K10 Section 6.4.10). There is no `volumes`: a volume
/// goes only with its application.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PruneMember {
    Containers,
    Images,
    Networks,
}

/// K10 Section 6.4.10: remove what no application of the machine uses.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DockerPrune {
    pub what: Vec<PruneMember>,
}

impl DockerPrune {
    /// At least one member, each one time.
    #[must_use]
    pub fn is_sound(&self) -> bool {
        let mut seen = std::collections::HashSet::new();
        !self.what.is_empty() && self.what.iter().all(|member| seen.insert(*member))
    }
}

/// What `adopted_apply` does to the project. There is no `down` (K10 Section 6.4.7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AdoptedVerb {
    Up,
    Stop,
    Restart,
}

/// K10 Section 6.4.7: an adopted project, run at the machine from its recorded paths.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AdoptedApply {
    pub project: String,
    pub action: AdoptedVerb,
    pub pull: bool,
}

impl AdoptedApply {
    /// The rules of the hub (R-823): `pull` only with `up`, and never a project of Anima.
    /// The machine decides whether the project is adopted.
    #[must_use]
    pub fn permitted(&self) -> bool {
        let sound = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
        (!self.pull || self.action == AdoptedVerb::Up)
            && !self.project.starts_with("anima-")
            && (1..=63).contains(&self.project.len())
            && self.project.bytes().next().is_some_and(sound)
            && self
                .project
                .bytes()
                .all(|byte| sound(byte) || b"-_".contains(&byte))
    }
}

/// What a removal took away (K10 Section 7): a member only for what the item named.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Removed {
    pub containers: Freed,
    pub networks: Freed,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volumes: Option<Freed>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images: Option<Freed>,
}

/// The count and the bytes that the engine says it freed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Freed {
    pub count: u64,
    pub bytes: u64,
}

/// The observed result of the managed application's health phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ApplicationHealth {
    Healthy,
    Unhealthy,
    NoCheck,
    NotWaited,
    #[serde(other)]
    Unknown,
}

/// A host item has no repository member, even when serialized by the same work route as jobs.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HostWork {
    /// H89. Only for an exact Apply/Back offered to a capable, current signer.
    #[serde(
        rename = "applicationConfigurationV1",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub application_configuration_v1: bool,
    /// HOST-070. Only for an `application_apply` offered to a claimant that can cancel it (K10
    /// Section 6.4.6, version 0.13): the holder then starts it as cancellable.
    #[serde(
        rename = "applicationApplyCancelV1",
        skip_serializing_if = "std::ops::Not::not"
    )]
    pub application_apply_cancel_v1: bool,
    pub id: Uuid,
    #[serde(rename = "type")]
    pub work_type: WorkType,
    pub kind: WorkKind,
    pub attempt: u32,
    pub lease: Lease,
    pub limits: Limits,
    pub project: Option<Uuid>,
    pub secrets: Vec<String>,
    pub parameters: serde_json::Value,
}
