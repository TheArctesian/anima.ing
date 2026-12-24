//! The K1 types of the Updates group and of `Device.update` (R-900 item 3; K8 Section 8.4).
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum and SimpleObject derives generate async trait impls"
)]

use async_graphql::{Enum, ID, InputObject, SimpleObject};
use chrono::{DateTime, Utc};

use super::super::{
    aim::Phase,
    model::Cause,
    state::State,
    store::{Fault, RecordedRollout},
    window::Automatically,
};
use crate::fleet::maintenance::Weekday;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum DeviceUpdateState {
    EnrolAgain,
    UpdatedWithAnimaOs,
    ManualInstallation,
    SetOff,
    Held,
    Refused,
    RolledBack,
    NotConnected,
    Updating,
    Checking,
    WaitingForStep,
    Available,
    UpToDate,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum UpdateCause {
    RecordSignature,
    RecordMismatch,
    FileMismatch,
    LowerVersion,
    NotReplaceable,
    FetchFailed,
    NoSpace,
    StartFailed,
    NoCheck,
    Asked,
    Failed,
}

impl From<Cause> for UpdateCause {
    fn from(cause: Cause) -> Self {
        match cause {
            Cause::RecordSignature => Self::RecordSignature,
            Cause::RecordMismatch => Self::RecordMismatch,
            Cause::FileMismatch => Self::FileMismatch,
            Cause::LowerVersion => Self::LowerVersion,
            Cause::NotReplaceable => Self::NotReplaceable,
            Cause::FetchFailed => Self::FetchFailed,
            Cause::NoSpace => Self::NoSpace,
            Cause::StartFailed => Self::StartFailed,
            Cause::NoCheck => Self::NoCheck,
            Cause::Asked => Self::Asked,
            Cause::Failed => Self::Failed,
        }
    }
}

/// The K1 state and its cause.
#[must_use]
pub fn state_of(state: State) -> (DeviceUpdateState, Option<UpdateCause>) {
    match state {
        State::EnrolAgain => (DeviceUpdateState::EnrolAgain, None),
        State::ManualInstallation => (DeviceUpdateState::ManualInstallation, None),
        State::SetOff => (DeviceUpdateState::SetOff, None),
        State::Held => (DeviceUpdateState::Held, None),
        State::Refused(cause) => (DeviceUpdateState::Refused, Some(cause.into())),
        State::RolledBack(cause) => (DeviceUpdateState::RolledBack, Some(cause.into())),
        State::NotConnected => (DeviceUpdateState::NotConnected, None),
        State::Updating => (DeviceUpdateState::Updating, None),
        State::Checking => (DeviceUpdateState::Checking, None),
        State::WaitingForStep => (DeviceUpdateState::WaitingForStep, None),
        State::Available => (DeviceUpdateState::Available, None),
        State::UpToDate => (DeviceUpdateState::UpToDate, None),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct DeviceUpdate {
    pub state: DeviceUpdateState,
    pub cause: Option<UpdateCause>,
    pub told: Option<String>,
    pub available: Option<String>,
    pub tries: Option<i32>,
    pub held: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum UpdateAutomatically {
    Off,
    Machines,
    MachinesAndHub,
}

impl From<Automatically> for UpdateAutomatically {
    fn from(automatically: Automatically) -> Self {
        match automatically {
            Automatically::Off => Self::Off,
            Automatically::Machines => Self::Machines,
            Automatically::MachinesAndHub => Self::MachinesAndHub,
        }
    }
}

impl From<UpdateAutomatically> for Automatically {
    fn from(automatically: UpdateAutomatically) -> Self {
        match automatically {
            UpdateAutomatically::Off => Self::Off,
            UpdateAutomatically::Machines => Self::Machines,
            UpdateAutomatically::MachinesAndHub => Self::MachinesAndHub,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct UpdateWindow {
    pub days: Vec<Weekday>,
    pub start: String,
    pub hours: i32,
    pub time_zone: String,
}

#[derive(Clone, Debug, PartialEq, Eq, InputObject)]
pub struct UpdateWindowInput {
    pub days: Vec<Weekday>,
    pub start: String,
    pub hours: i32,
    pub time_zone: String,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct UpdateSetting {
    pub automatically: UpdateAutomatically,
    pub window: Option<UpdateWindow>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum ReleaseHostFault {
    Address,
    Unreachable,
    Status,
    Refused,
    Disk,
    Late,
}

impl From<Fault> for ReleaseHostFault {
    fn from(fault: Fault) -> Self {
        match fault {
            Fault::Address => Self::Address,
            Fault::Unreachable => Self::Unreachable,
            Fault::Status => Self::Status,
            Fault::Refused => Self::Refused,
            Fault::Disk => Self::Disk,
            Fault::Late => Self::Late,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct ReleaseHostRead {
    pub at: DateTime<Utc>,
    pub fault: Option<ReleaseHostFault>,
    /// Each release that a machine runs or keeps as its previous version and that the release
    /// host did not have at this read (R-908 item 3).
    pub missing: Vec<MissingRelease>,
}

/// A release that the hub cannot keep because the release host does not have it (R-908 item 3).
#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct MissingRelease {
    pub version: String,
    pub target: String,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct DaemonRelease {
    pub version: String,
    pub target: String,
    pub restore_needed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct DaemonVersionCount {
    pub version: Option<String>,
    pub machines: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum RolloutState {
    Running,
    Paused,
    Stopped,
    RolledBack,
    Finished,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct RolloutStep {
    pub devices: Vec<ID>,
    pub started_at: Option<DateTime<Utc>>,
    pub good_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
#[graphql(name = "Rollout")]
pub struct RolloutView {
    pub id: ID,
    pub version: String,
    pub started_at: DateTime<Utc>,
    pub automatic: bool,
    pub state: RolloutState,
    pub first_device_id: Option<ID>,
    pub stopped_for: Option<ID>,
    pub steps: Vec<RolloutStep>,
}

impl From<&RecordedRollout> for RolloutView {
    fn from(rollout: &RecordedRollout) -> Self {
        let state = match rollout.phase() {
            Phase::RolledBack => RolloutState::RolledBack,
            Phase::Stopped => RolloutState::Stopped,
            Phase::Finished => RolloutState::Finished,
            Phase::Paused if rollout.stopped_for.is_some() => RolloutState::Stopped,
            Phase::Paused => RolloutState::Paused,
            Phase::Running => RolloutState::Running,
        };
        let id = |device: &crate::ids::DeviceId| ID(device.to_string());
        Self {
            id: ID(rollout.id.to_string()),
            version: rollout.version.to_string(),
            started_at: rollout.started_at,
            automatic: rollout.automatic,
            state,
            first_device_id: rollout.first_device.as_ref().map(id),
            stopped_for: rollout.stopped_for.as_ref().map(id),
            steps: rollout
                .steps
                .iter()
                .map(|step| RolloutStep {
                    devices: step.machines.iter().map(id).collect(),
                    started_at: step.started_at,
                    good_at: step.good_at,
                })
                .collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct Updates {
    pub hub_version: Option<String>,
    pub releases: Vec<DaemonRelease>,
    pub versions_in_use: Vec<DaemonVersionCount>,
    pub rollout: Option<RolloutView>,
    pub setting: UpdateSetting,
    pub release_host: Option<ReleaseHostRead>,
}
