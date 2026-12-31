//! The Anima daemon's side of the hub (K8, MET-011 to MET-018, R-092 D-1).
//! Codes and tokens are kept only as SHA-256 and reach no log, event, error or other response (LOG-007).
//! Only the routes and the GraphQL mutations read the OS random source.

mod admission;
mod credential;
pub(super) mod device_key;
mod enrolment;
#[cfg(unix)]
mod handoffs;
mod keys;
mod managed_code;
mod push;
mod refusals;
mod renewal;
mod routes;
mod screen_sharing;
mod stale;
mod store;
#[cfg(test)]
pub(crate) use store::staging_enrollment;
#[cfg(test)]
mod tests;
mod throttle;
mod turns;
mod update;
mod work;

use chrono::TimeDelta;
use zeroize::Zeroizing;

#[cfg(test)]
use enrolment::make_code;
pub use enrolment::{DaemonEnrolment, enrol_code};
pub(super) use enrolment::{own_device_code, revoke};
pub use push::sign_ins::{AfterCommit, CopiesError, SignInCopies};
pub use routes::daemon_router;
pub use stale::spawn_stale_watch;
pub(crate) use store::follow::FollowEnrollments;
pub(super) use store::{
    build::builds as daemon_builds, daemon_needs, daemon_versions, ended_tokens, recoverable,
    stale_since,
};
pub use work::{LaunchTools, ThreadTools, ToolAnswer, ToolAsk, ToolRun, ToolsFailed};

use chrono::{DateTime, Utc};
use sqlx::PgConnection;

use crate::{
    fleet::{agent_usage, devices, events},
    ids::DeviceId,
};

/// How long an enrolment code works (MET-012).
const CODE_LIFETIME: TimeDelta = TimeDelta::minutes(15);

/// How long a daemon token works, from enrolment or renewal (MET-013).
const TOKEN_LIFETIME: TimeDelta = TimeDelta::days(365);

/// A need reported this soon after a batch predates the person's approval, so it is not set (R-364).
const FRESH_BATCH: TimeDelta = TimeDelta::seconds(5);

fn need_gone(device: DeviceId, name: &str) -> events::NewEvent {
    events::NewEvent {
        severity: events::Severity::Info,
        source: events::Source::Metrics,
        device: Some((device, name.to_owned())),
        message: format!("The daemon on {name} no longer waits for a person."),
        actor: events::ActorKind::Hub,
    }
}

/// `None` when the device has no daemon token, else whether the need changed (R-364).
pub(super) async fn set_need(
    conn: &mut PgConnection,
    device: DeviceId,
    need: Option<&str>,
    now: DateTime<Utc>,
) -> Result<Option<bool>, sqlx::Error> {
    store::set_need(conn, device, need, now - FRESH_BATCH).await
}

/// Messages are fixed text: no code, token, body or SQL (LOG-007).
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("the event log cannot be written")]
    Events(#[from] events::Error),
    #[error("the OS random source failed")]
    Random(#[source] getrandom::Error),
    #[error("the device does not exist")]
    NoDevice,
    #[error("the device cannot be read")]
    Devices(#[source] devices::Error),
    #[error("the metrics cannot be stored")]
    Metrics(#[from] super::Error),
    #[error("the agent usage cannot be stored")]
    AgentUsage(#[from] agent_usage::Error),
    #[error("the operational key cannot be given")]
    Keys(#[source] crate::fleet::credentials::operational::Error),
    #[error("the job cannot be given or changed")]
    Jobs(#[source] crate::work::jobs::Error),
    #[error("the sign-in report cannot be stored")]
    SignIns(#[source] push::sign_ins::CopiesError),
    #[error("the rollout cannot be read or kept")]
    Rollout(#[from] crate::fleet::rollout::Error),
    #[error("the report of the Anima OS updater cannot be kept")]
    OsUpdates(#[from] crate::fleet::os_updates::Error),
    #[error("the checks of the machine cannot be kept")]
    MachineChecks(#[from] crate::fleet::machine_checks::Error),
}

impl From<devices::Error> for Error {
    fn from(error: devices::Error) -> Self {
        match error {
            devices::Error::NotFound(_) => Self::NoDevice,
            other => Self::Devices(other),
        }
    }
}

/// Wiped on drop (R-092 D-1).
pub(super) fn random<const N: usize>() -> Result<Zeroizing<[u8; N]>, Error> {
    let mut bytes = Zeroizing::new([0_u8; N]);
    getrandom::fill(bytes.as_mut_slice()).map_err(Error::Random)?;
    Ok(bytes)
}
