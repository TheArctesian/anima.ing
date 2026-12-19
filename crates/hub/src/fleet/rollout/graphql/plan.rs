//! `rolloutPlan` (OD-W72): the steps that `startRollout` would keep now. The read takes what the
//! start takes (`Facts`, `pressed`) and plans with the rule that the start calls (`steps::press`,
//! ROL-023, ROL-025, R-908 item 2). It writes nothing.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum and SimpleObject derives generate async trait impls"
)]

use std::collections::HashMap;

use async_graphql::{Enum, ID, Result, SimpleObject};
use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::{
    super::{
        membership::{LeftOut, left_out},
        model::{Machine, Reach, Release},
        steps::{Refusal, press},
        store,
    },
    failed,
};
use crate::{
    api_errors::{ErrorCode, coded, internal},
    fleet::{builds::Version, devices, metrics},
    ids::DeviceId,
};

/// What a press reads: each machine as the rules read it at `now`, with the daemon tokens that
/// ended (ROL-043) and the computer of the hub (R-908 item 2), and each release that the hub holds.
pub(super) struct Facts {
    pub(super) machines: Vec<Machine>,
    pub(super) held: Vec<Release>,
}

impl Facts {
    pub(super) async fn read(db: &PgPool, now: DateTime<Utc>) -> Result<Self> {
        let held = store::held(db)
            .await
            .map_err(failed)?
            .into_iter()
            .map(|held| held.release)
            .collect();
        let recorded = store::machines(db).await.map_err(failed)?;
        let devices: Vec<DeviceId> = recorded.iter().map(|machine| machine.device).collect();
        let ended = metrics::ended_daemon_tokens(db, &devices, now)
            .await
            .map_err(internal)?;
        let hubs = devices::hub_computers(db).await.map_err(internal)?;
        let machines = recorded
            .iter()
            .map(|machine| {
                machine
                    .machine(now, ended.contains(&machine.device))
                    .on_hubs(&hubs)
            })
            .collect();
        Ok(Self { machines, held })
    }
}

/// The version and the first machine of a press, as `startRollout` and `rolloutPlan` take them.
pub(super) fn pressed(version: &str, first: Option<&ID>) -> Result<(Version, Option<DeviceId>)> {
    let version: Version = version.parse().map_err(|_| {
        coded(
            "The version is not MAJOR.MINOR.PATCH.",
            ErrorCode::Validation,
        )
    })?;
    let first = first
        .map(|id| id.parse::<DeviceId>())
        .transpose()
        .map_err(|_| coded("No such device.", ErrorCode::NotFound))?;
    Ok((version, first))
}

/// Why `startRollout` would refuse the plan now (K1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum RolloutPlanRefusal {
    NoRelease,
    NoMachine,
    FirstMachine,
    InProgress,
}

impl From<Refusal> for RolloutPlanRefusal {
    fn from(refusal: Refusal) -> Self {
        match refusal {
            Refusal::NoRelease => Self::NoRelease,
            Refusal::NoMachine => Self::NoMachine,
            Refusal::FirstMachine => Self::FirstMachine,
        }
    }
}

/// Why a rollout leaves a machine out (K1; ROL-028, ROL-043, ROL-044).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum RolloutLeftOutReason {
    EnrolAgain,
    ManualInstallation,
    SetOff,
    Held,
    NoRelease,
    UpToDate,
}

impl From<LeftOut> for RolloutLeftOutReason {
    fn from(reason: LeftOut) -> Self {
        match reason {
            LeftOut::EnrolAgain => Self::EnrolAgain,
            LeftOut::ManualInstallation => Self::ManualInstallation,
            LeftOut::SetOff => Self::SetOff,
            LeftOut::Held => Self::Held,
            LeftOut::NoRelease => Self::NoRelease,
            LeftOut::UpToDate => Self::UpToDate,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct RolloutPlanMachine {
    pub device_id: ID,
    pub device_name: String,
    pub connected: bool,
    pub hub_computer: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct RolloutPlanStep {
    pub machines: Vec<RolloutPlanMachine>,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct RolloutLeftOut {
    pub device_id: ID,
    pub device_name: String,
    pub reason: RolloutLeftOutReason,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
#[graphql(name = "RolloutPlan")]
pub struct RolloutPlanView {
    pub version: String,
    pub steps: Vec<RolloutPlanStep>,
    pub left_out: Vec<RolloutLeftOut>,
    pub refusal: Option<RolloutPlanRefusal>,
}

/// The plan of a press of `version` with `first` at `now`.
///
/// # Errors
///
/// The database failed.
pub(super) async fn plan(
    db: &PgPool,
    (version, first): (Version, Option<DeviceId>),
    now: DateTime<Utc>,
) -> Result<RolloutPlanView> {
    let facts = Facts::read(db, now).await?;
    let open = store::any_open(db).await.map_err(failed)?;
    let names: HashMap<DeviceId, String> = devices::list(db)
        .await
        .map_err(internal)?
        .into_iter()
        .map(|device| (device.id, device.name))
        .collect();
    // A device removed since the read of the machines keeps its ID as its name.
    let name = |device: DeviceId| {
        names
            .get(&device)
            .cloned()
            .unwrap_or_else(|| device.to_string())
    };
    let by_id: HashMap<DeviceId, &Machine> = facts
        .machines
        .iter()
        .map(|machine| (machine.device, machine))
        .collect();
    let planned = press(&facts.machines, version, &facts.held, first);
    let (steps, refusal) = match planned {
        _ if open => (Vec::new(), Some(RolloutPlanRefusal::InProgress)),
        Ok(steps) => (steps, None),
        Err(refusal) => (Vec::new(), Some(refusal.into())),
    };
    let machine = |device: DeviceId| RolloutPlanMachine {
        device_id: ID(device.to_string()),
        device_name: name(device),
        connected: by_id
            .get(&device)
            .is_some_and(|machine| machine.reach == Reach::Connected),
        hub_computer: by_id.get(&device).is_some_and(|machine| machine.with_hub),
    };
    Ok(RolloutPlanView {
        version: version.to_string(),
        steps: steps
            .into_iter()
            .map(|step| RolloutPlanStep {
                machines: step.into_iter().map(machine).collect(),
            })
            .collect(),
        left_out: left_out(&facts.machines, version, &facts.held)
            .into_iter()
            .map(|(device, reason)| RolloutLeftOut {
                device_id: ID(device.to_string()),
                device_name: name(device),
                reason: reason.into(),
            })
            .collect(),
        refusal,
    })
}
