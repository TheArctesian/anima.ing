//! The job queue of the work route (K10, R-209; PRO-050, PRO-051).
//! The hub never names a command: a job has a type of a fixed list and that type's object.

mod application_apply;
mod artifacts;
pub(in crate::work) mod catalogue_overrides;
mod claiming;
mod device_work;
mod enqueue;
mod follow;
pub(in crate::work) mod repository_source;
pub(crate) use follow::{
    Enrollment, EnrollmentCheck, EnrollmentResult, FollowAnswer, FollowRegistry,
};
pub mod graphql;
mod hosting;
mod lifecycle;
mod model;
mod model_work;
/// What `model-permit` reads for a machine by itself.
#[derive(Clone, Copy)]
pub struct LocalPolicy {
    /// Local-only machines may still return a displaced pin.
    pub share: PoolPolicy,
    /// The limits that the daemon keeps for the models of voice control (VOC-044).
    pub standing: StandingPolicy,
}

pub use model_work::{ModelBudget, ModelPolicy, PoolPolicy, ReportNote, StandingPolicy};
mod pinning;
mod placement;
mod reasons;
mod reporting;
mod results;
mod store;
#[cfg(test)]
pub(crate) use store::history::staging_installation;
#[cfg(test)]
mod tests;
mod trail;

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{HostWork, Reported, StopReason, WorkJob, WorkType};
use sqlx::{PgConnection, PgPool, Postgres, Transaction};
use uuid::Uuid;

use enqueue::queued;

pub(in crate::work) use application_apply::enqueue_repository_apply;
pub(in crate::work) use application_apply::lock_application_binding;
pub(crate) use application_apply::prepare_application_apply;
pub use application_apply::{
    ApplicationFiles, ReleasedApplicationFile, application_bound, enqueue_application_apply,
};
pub(crate) use application_apply::{catalogue_file_requires_enrollment, take_application_file};
pub use artifacts::{ArtifactAccess, ArtifactGuard, artifact_access};
pub(crate) use checkout::{CheckoutSource, SourceSubmission};
pub(super) use claiming::checkout;
pub use claiming::claim;
pub use claiming::graphics::GraphicsClaims;
pub(crate) use claiming::{Dispatch, claim_in};
pub use device_work::MachineWork;
#[cfg(unix)]
pub(crate) use enqueue::retained_holder;
pub use enqueue::{enqueue, enqueue_in};
pub(crate) use enqueue::{enqueue_source, recover_source, submitted};
pub use hosting::{
    enqueue_adopted_apply, enqueue_application_back, enqueue_application_remove,
    enqueue_container_action, enqueue_docker_prune,
};
pub use model::{Fault, Job, Machine, NewJob, State, Target};
pub(crate) use pinning::{SourceBuildPlacement, SourceNode, set_source_pin, source_placement};
pub use pinning::{exclude, pin_project, placement_reason, unpin_project};
pub use placement::{Unfit, Verdict};
pub use reasons::Decision;
pub(crate) use reporting::{ConfigurationReport, ReportEvidence, report_in};
pub use reporting::{end_lost, report};
pub(crate) use repository_source::{
    ENABLED as APPLIED_SOURCE_DISPOSABLE, SourceConfirmation, settle as settle_repository_source,
};
pub use store::model_work::bandwidth;
pub(crate) use store::model_work::serving_jobs;
pub use store::work_switch::{blocks_dispatch, set_device_work, takes_work};

use crate::{
    fleet::events::{self, Bus, ClientAddr, Operator},
    ids::{DeviceId, JobId},
};

/// Retire that device's H89 stamps and grants with the daemon's enrollment change.
///
/// # Errors
/// A transaction or database error leaves the enrollment change unapplied too.
pub(crate) async fn invalidate_application_configuration(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<(), sqlx::Error> {
    store::configuration::invalidate(conn, device).await?;
    repository_source::invalidate(conn, device).await
}

/// Read-only projection of a source build, scoped to the source recipe.
///
/// # Errors
/// Database failure or an unreadable job.
pub async fn source_job(db: &PgPool, id: JobId) -> Result<Option<Job>, Error> {
    store::source_job(db, id).await
}

/// Read an action result without exposing any other work kind.
///
/// # Errors
/// Database or stored-record failure.
pub async fn container_action(db: &PgPool, id: JobId) -> Result<Option<Job>, Error> {
    store::hosting::request(db, id, WorkType::ContainerAction).await
}

/// Read the metadata of a managed Compose apply by its job ID.
///
/// # Errors
/// Database or stored-record failure.
pub async fn application_apply(db: &PgPool, id: JobId) -> Result<Option<Job>, Error> {
    store::hosting::request(db, id, WorkType::ApplicationApply).await
}

/// The managed Compose applies of one device that run, or that ended in the last 15 minutes (HSE-025).
///
/// # Errors
/// Database or stored-record failure.
pub async fn application_applies(
    db: &PgPool,
    device: crate::ids::DeviceId,
    now: DateTime<Utc>,
) -> Result<Vec<Job>, Error> {
    store::hosting::applies_of(db, device, now - TimeDelta::minutes(15)).await
}

/// The step lines of one apply, cleaned again and cut to the last 64 KiB (K10 Section 7).
///
/// # Errors
/// Database failure.
pub async fn application_apply_log(db: &PgPool, id: JobId) -> Result<String, Error> {
    let mut conn = db.acquire().await?;
    let mut log = trail::clean_log(&store::log_of(&mut conn, id).await?);
    let start = log.ceil_char_boundary(log.len().saturating_sub(64 * 1024));
    log.drain(..start);
    Ok(log)
}

/// One way back of an application by its ID.
///
/// # Errors
/// Storage failure.
pub async fn application_back(db: &PgPool, id: JobId) -> Result<Option<Job>, Error> {
    store::hosting::request(db, id, WorkType::ApplicationBack).await
}

/// One application removal by its ID.
///
/// # Errors
/// Storage failure.
pub async fn application_remove(db: &PgPool, id: JobId) -> Result<Option<Job>, Error> {
    store::hosting::request(db, id, WorkType::ApplicationRemove).await
}

/// One `adopted_apply` by its ID.
///
/// # Errors
/// `Database` when the query fails; `Unreadable` for a row this version does not read.
pub async fn adopted_apply(db: &PgPool, id: JobId) -> Result<Option<Job>, Error> {
    store::hosting::request(db, id, WorkType::AdoptedApply).await
}

/// The list of adopted projects that the device last reported (K10 Section 7); `None` when it
/// sent none.
///
/// # Errors
/// `Database` when the query fails; `Unreadable` for a row this version does not read.
pub async fn adopted_list(
    db: &PgPool,
    device: crate::ids::DeviceId,
) -> Result<Option<daemon_core::wire::AdoptedList>, Error> {
    store::hosting::adopted::of(db, device).await
}

/// One clean-up of a machine by its ID.
///
/// # Errors
/// Storage failure.
pub async fn docker_prune(db: &PgPool, id: JobId) -> Result<Option<Job>, Error> {
    store::hosting::request(db, id, WorkType::DockerPrune).await
}

/// Completed managed applications of this device among the observed IDs.
///
/// # Errors
/// Database failure.
pub(crate) async fn installed_applications(
    db: &PgPool,
    device: crate::ids::DeviceId,
    candidates: &[Uuid],
) -> Result<std::collections::HashSet<Uuid>, Error> {
    store::hosting::installed_applications(db, device, candidates).await
}

/// Devices with a recent paired Compose apply advertisement.
///
/// # Errors
/// Database failure.
pub async fn application_apply_targets(
    db: &PgPool,
    now: DateTime<Utc>,
) -> Result<Vec<(crate::ids::DeviceId, String)>, Error> {
    store::hosting::apply_targets(db, now - placement::FRESH).await
}

/// Whether the named daemon recently advertised its paired hosting service.
///
/// # Errors
/// Database failure.
pub async fn container_actions_available(
    db: &PgPool,
    device: crate::ids::DeviceId,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    store::hosting::available(db, device, now - placement::FRESH).await
}

/// Whether the named machine hosts applications: it asked for that work a short time ago and the
/// operator did not switch its work off.
///
/// # Errors
/// Database failure.
pub async fn hosts_applications(
    conn: &mut sqlx::PgConnection,
    device: crate::ids::DeviceId,
    now: DateTime<Utc>,
) -> Result<bool, sqlx::Error> {
    store::hosting::hosts_applications(conn, device, now - claiming::scope::HOSTING_KEPT).await
}

pub const LEASE_SWEEP: std::time::Duration = std::time::Duration::from_secs(30);

/// A device that never asked for work has no entry (USE-004, CMP-002).
///
/// # Errors
/// `Database` when the query fails; `Unreadable` for a stored row this version does not read.
pub async fn machines(
    db: &PgPool,
) -> Result<std::collections::HashMap<crate::ids::DeviceId, Machine>, Error> {
    store::machines(db).await
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("the job is not valid: {0}")]
    Invalid(&'static str),
    /// No different machine is taken in its place (ROU-006, JOB-014).
    #[error("the job names a machine that cannot run it: {0}")]
    NoFit(String),
    #[error("database error")]
    Database(#[from] sqlx::Error),
    #[error("a stored job row cannot be read")]
    Unreadable,
    #[error("the device policy cannot be read")]
    ModelPolicy,
    #[error("the event log cannot be written")]
    Events(#[from] events::Error),
    #[error("the consent at the machine of a route cannot be written")]
    Routes(#[from] crate::work::routes::Error),
    /// A check or a web interface entry of an installed application (HOST-008).
    #[error("the check or the web interface of the application cannot be added")]
    Watched(#[source] Box<dyn std::error::Error + Send + Sync>),
    /// The notice of a failed install or update (HOST-036).
    #[error("the notice of the failed application work cannot be queued")]
    Notice(#[source] Box<dyn std::error::Error + Send + Sync>),
}

#[derive(Clone, Copy)]
pub struct Queue<'a> {
    pub db: &'a PgPool,
    pub bus: &'a Bus,
}

pub type Asker = (Operator, ClientAddr);

#[derive(Debug, PartialEq)]
pub enum Claimed {
    /// No job for this machine now (`204`).
    Nothing,
    /// The hub gives this machine no work (`403 WORK_OFF`).
    Off,
    Job(Box<WorkJob>),
    Host(Box<HostWork>),
    Model(Box<model_work::ModelWork>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reporting {
    Reported(Reported),
    /// `409 NOT_HOLDER`.
    NotHolder,
    /// `400 MALFORMED`.
    Malformed,
    /// `403 WORK_OFF`.
    Off,
}

pub(super) async fn ended<T>(
    tx: Transaction<'_, Postgres>,
    outcome: Result<T, Error>,
) -> Result<T, Error> {
    match outcome {
        Ok(value) => {
            tx.commit().await?;
            Ok(value)
        }
        Err(error) => {
            tx.rollback().await?;
            Err(error)
        }
    }
}

/// The jobs with these ids; an id with no job is left out.
///
/// # Errors
/// `Database` when they cannot be read; `Unreadable` for a row this version does not read.
pub async fn jobs_of(conn: &mut PgConnection, ids: &[JobId]) -> Result<Vec<Job>, Error> {
    store::jobs_of(conn, ids).await
}

/// The newest job of `work_type` that each machine ended `done`, for example the last model
/// state of each machine (K11 Section 8).
///
/// # Errors
/// `Database` when they cannot be read; `Unreadable` for a row this version does not read.
pub async fn newest_done(conn: &mut PgConnection, work_type: WorkType) -> Result<Vec<Job>, Error> {
    store::newest_done(conn, work_type).await
}

/// Whether `device` holds a job that did not end.
///
/// # Errors
/// `Database` when the jobs cannot be read.
pub async fn at_work(db: &PgPool, device: DeviceId) -> Result<bool, Error> {
    store::at_work(db, device).await
}

/// A queued job stops at once; a held job's holder gets it in its next report (K10 Section 7).
///
/// # Errors
/// `Database` or `Events` when the change cannot be written; nothing is changed then.
pub async fn stop(
    queue: Queue<'_>,
    (id, reason): (JobId, StopReason),
    asker: Asker,
    now: DateTime<Utc>,
) -> Result<Option<Job>, Error> {
    let mut tx = queue.db.begin().await?;
    let outcome = stop_in(&mut tx, (id, reason), asker, now).await;
    ended(tx, outcome).await
}

/// [`stop`] in the caller's transaction, so that a copy and the stop of its pull are written
/// together (the copies of the compute domain).
///
/// # Errors
/// As [`stop`].
pub async fn stop_in(
    conn: &mut PgConnection,
    (id, reason): (JobId, StopReason),
    asker: Asker,
    now: DateTime<Utc>,
) -> Result<Option<Job>, Error> {
    let Some(job) = store::job_locked(conn, id).await? else {
        return Ok(None);
    };
    let Some(next) = lifecycle::stop_asked(&job, reason, now) else {
        return Ok(None);
    };
    store::save(conn, &next).await?;
    trail::stop_asked(conn, &next, reason, (asker, now)).await?;
    Ok(Some(next))
}

/// # Errors
/// `Database` when it cannot be read.
pub async fn job_with_log(queue: Queue<'_>, id: JobId) -> Result<Option<(Job, String)>, Error> {
    let mut tx = queue.db.begin().await?;
    let outcome = async {
        let Some(job) = store::job_locked(&mut tx, id).await? else {
            return Ok(None);
        };
        let log = store::log_of(&mut tx, id).await?;
        Ok(Some((job, log)))
    }
    .await;
    ended(tx, outcome).await
}
