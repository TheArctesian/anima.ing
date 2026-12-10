//! K10 admission and dispatch for an exact container action on one enrolled machine.
mod adopted;

pub use adopted::enqueue_adopted_apply;

use chrono::{DateTime, Utc};
use daemon_core::wire::{
    ApplicationRemove, Claim, ContainerAction, DockerPrune, HostWork, Lease, Limits, Switch,
    WorkKind, WorkOs, WorkType,
};
use sqlx::PgConnection;

use super::{
    Claimed, Error, Job, Machine, NewJob, State, Target, ended, lifecycle, queued, store, trail,
};
use crate::{
    fleet::{
        devices,
        events::{self, ClientAddr, Operator},
    },
    ids::DeviceId,
};

/// Queue an exact Docker action on the named device after the caller authorizes the write.
///
/// # Errors
/// Invalid actor, target or action, duplicate or throttled submission, or storage failure.
pub async fn enqueue_container_action(
    queue: super::Queue<'_>,
    (device, action): (DeviceId, &ContainerAction),
    asker: super::Asker,
    now: DateTime<Utc>,
) -> Result<Job, Error> {
    let parameters = serde_json::to_value(action).map_err(|_| Error::Unreadable)?;
    super::enqueue(
        queue,
        NewJob {
            work_type: WorkType::ContainerAction,
            kind: WorkKind::Host,
            os: Some(WorkOs::Linux),
            architecture: None,
            project: None,
            target: Target::Host,
            limits: Limits {
                seconds: 120,
                idle_seconds: 1,
                memory_bytes: 1,
                disk_bytes: 1,
                orphan_seconds: 1,
            },
            secrets: Vec::new(),
            parameters,
            machine: Some(device),
        },
        asker,
        now,
    )
    .await
}

/// The most seconds of an `application_remove` (K10 Section 4).
const REMOVE_SECONDS: u64 = 600;

/// Queue the removal of a managed application on the machine it is bound to, for an operator
/// session: it can delete data, so no API key queues it (OD-HOST-16).
///
/// # Errors
/// An unknown application, a wrong actor, a duplicate, or a storage failure.
pub async fn enqueue_application_remove(
    queue: super::Queue<'_>,
    removal: &ApplicationRemove,
    (asker, now): (super::Asker, DateTime<Utc>),
) -> Result<Job, Error> {
    use events::TokenKind;
    if !matches!(
        asker.0.actor.token(),
        Some(TokenKind::Login | TokenKind::Browser)
    ) {
        return Err(Error::Invalid("a removal requires an operator session"));
    }
    let parameters = serde_json::to_value(removal).map_err(|_| Error::Unreadable)?;
    let mut tx = queue.db.begin().await?;
    let outcome = async {
        let device = store::application_files::machine_of(&mut tx, removal.application)
            .await?
            .ok_or(Error::Invalid("Anima did not install this application"))?;
        let job = queued(removal_job(device, parameters), now);
        admit(&mut tx, &job, &asker.0, now).await?;
        store::insert(&mut tx, &job, None).await?;
        trail::queued(&mut tx, &job, asker, now).await?;
        Ok(job)
    }
    .await;
    ended(tx, outcome).await
}

/// Queue the clean-up of a machine (HOST-023), for an operator session: it removes things, so no
/// API key and no MCP tool queues it (K10 Section 6.4.12).
///
/// # Errors
/// A wrong actor, an unknown machine, a duplicate, or a storage failure.
pub async fn enqueue_docker_prune(
    queue: super::Queue<'_>,
    (device, prune): (DeviceId, &DockerPrune),
    (asker, now): (super::Asker, DateTime<Utc>),
) -> Result<Job, Error> {
    use events::TokenKind;
    if !matches!(
        asker.0.actor.token(),
        Some(TokenKind::Login | TokenKind::Browser)
    ) {
        return Err(Error::Invalid("a clean-up requires an operator session"));
    }
    let parameters = serde_json::to_value(prune).map_err(|_| Error::Unreadable)?;
    let mut job = removal_job(device, parameters);
    job.work_type = WorkType::DockerPrune;
    super::enqueue(queue, job, asker, now).await
}

fn removal_job(device: DeviceId, parameters: serde_json::Value) -> NewJob {
    NewJob {
        work_type: WorkType::ApplicationRemove,
        kind: WorkKind::Host,
        os: Some(WorkOs::Linux),
        architecture: None,
        project: None,
        target: Target::Host,
        limits: Limits {
            seconds: REMOVE_SECONDS,
            idle_seconds: 1,
            memory_bytes: 1,
            disk_bytes: 1,
            orphan_seconds: 1,
        },
        secrets: Vec::new(),
        parameters,
        machine: Some(device),
    }
}

pub(super) fn validate(job: &NewJob) -> Result<(), Error> {
    if job.work_type == WorkType::ApplicationRemove {
        return validate_removal(job);
    }
    if job.work_type == WorkType::DockerPrune {
        return validate_prune(job);
    }
    if job.work_type == WorkType::AdoptedApply {
        return adopted::validate(job);
    }
    let action = serde_json::from_value::<ContainerAction>(job.parameters.clone())
        .ok()
        .filter(ContainerAction::full_id);
    if job.work_type != WorkType::ContainerAction
        || job.machine.is_none()
        || job.project.is_some()
        || job.os.is_some_and(|os| os != WorkOs::Linux)
        || job.architecture.is_some()
        || job.target != Target::Host
        || !job.secrets.is_empty()
        || job.limits.seconds > 120
        || action.is_none()
    {
        return Err(Error::Invalid(
            "the container action must name one machine and a full container ID",
        ));
    }
    Ok(())
}

fn validate_removal(job: &NewJob) -> Result<(), Error> {
    let removal = serde_json::from_value::<ApplicationRemove>(job.parameters.clone())
        .ok()
        .filter(|removal| !removal.application.is_nil());
    if job.machine.is_none()
        || job.project.is_some()
        || job.os.is_some_and(|os| os != WorkOs::Linux)
        || job.architecture.is_some()
        || job.target != Target::Host
        || !job.secrets.is_empty()
        || job.limits.seconds > REMOVE_SECONDS
        || removal.is_none()
    {
        return Err(Error::Invalid(
            "the removal must name one machine and one application",
        ));
    }
    Ok(())
}

fn validate_prune(job: &NewJob) -> Result<(), Error> {
    let prune = serde_json::from_value::<DockerPrune>(job.parameters.clone())
        .ok()
        .filter(DockerPrune::is_sound);
    if job.machine.is_none()
        || job.project.is_some()
        || job.os.is_some_and(|os| os != WorkOs::Linux)
        || job.architecture.is_some()
        || job.target != Target::Host
        || !job.secrets.is_empty()
        || job.limits.seconds > REMOVE_SECONDS
        || prune.is_none()
    {
        return Err(Error::Invalid(
            "the clean-up must name one machine and at least one of containers, images, networks",
        ));
    }
    Ok(())
}

pub(super) async fn admit<'a>(
    conn: &mut PgConnection,
    job: &Job,
    operator: &'a Operator,
    now: DateTime<Utc>,
) -> Result<Option<&'a str>, Error> {
    use events::TokenKind;
    let key = match operator.actor.token() {
        Some(TokenKind::Login | TokenKind::Browser) => None,
        // The poller of a followed application source (task H23): its own apply only.
        None if operator.actor.kind() == events::ActorKind::Hub
            && job.asked.work_type == WorkType::ApplicationApply =>
        {
            None
        }
        // The `anima` command may ask for an adopted project (OD-NEW-h16adopt).
        Some(TokenKind::CommandLine) if job.asked.work_type == WorkType::AdoptedApply => None,
        Some(TokenKind::ApiKey) => Some(
            operator
                .actor
                .api_key_name()
                .ok_or(Error::Invalid("the API key has no name"))?,
        ),
        _ => {
            return Err(Error::Invalid(
                "container actions require a login or API key",
            ));
        }
    };
    let device = job
        .asked
        .machine
        .ok_or(Error::Invalid("the applications machine is missing"))?;
    devices::lock(conn, device)
        .await
        .map_err(|error| match error {
            devices::Error::NotFound(_) => {
                Error::Invalid("the applications machine does not exist")
            }
            devices::Error::Database(error) => Error::Database(error),
            _ => Error::Unreadable,
        })?;
    if store::hosting::duplicate(conn, device, (job, now)).await? {
        return Err(Error::Invalid("an equal host work item is already waiting"));
    }
    if let Some(key) = key
        && !store::hosting::key_has_room(conn, device, key, now).await?
    {
        return Err(Error::Invalid(
            "the API key reached its container work limit for this machine",
        ));
    }
    Ok(key)
}

pub(super) fn can_take(claim: &Claim) -> bool {
    claim.os == WorkOs::Linux
        && claim.applications == Switch::On
        && claim.types.iter().any(|kind| {
            matches!(
                kind,
                WorkType::ContainerAction
                    | WorkType::ApplicationApply
                    | WorkType::ApplicationRemove
                    | WorkType::DockerPrune
                    | WorkType::AdoptedApply
            )
        })
        && claim.kinds.contains(&WorkKind::Host)
}

pub(super) fn occupies_mutation(job: &Job) -> bool {
    matches!(
        job.state,
        State::Claimed | State::Preparing | State::Running
    ) && !is_stop(job)
}

/// Only `container_action` with `stop` is not counted and goes first (K10 Section 4); an
/// `adopted_apply` with `stop` changes Docker as each other item.
fn is_stop(job: &Job) -> bool {
    job.asked.work_type == WorkType::ContainerAction && job.asked.parameters["action"] == "stop"
}

pub(super) async fn claim_next(
    conn: &mut PgConnection,
    (machine, occupied, claim): (&Machine, bool, &Claim),
    (client, now): (ClientAddr, DateTime<Utc>),
) -> Result<Option<Claimed>, Error> {
    let allow_mutation = !occupied && !machine.off_by_operator;
    let Some(chosen) =
        store::hosting::next(conn, machine.device, (claim, allow_mutation, now)).await?
    else {
        return Ok(None);
    };
    let job = lifecycle::claimed(&chosen, machine.device, now);
    store::save(conn, &job).await?;
    super::trail::host_started(conn, &job, (machine.device, client, now)).await?;
    Ok(Some(Claimed::Host(Box::new(wire_item(&job)))))
}

fn wire_item(job: &Job) -> HostWork {
    HostWork {
        id: job.id.into(),
        work_type: job.asked.work_type,
        kind: job.asked.kind,
        attempt: job.attempt,
        lease: Lease {
            until: job.lease_ends_at.unwrap_or(job.changed_at),
        },
        limits: Limits {
            seconds: job.asked.limits.seconds,
            idle_seconds: 0,
            memory_bytes: 0,
            disk_bytes: 0,
            orphan_seconds: 0,
        },
        project: None,
        secrets: job.asked.secrets.clone(),
        parameters: job.asked.parameters.clone(),
    }
}

pub(super) async fn expire_waiting(
    conn: &mut PgConnection,
    now: DateTime<Utc>,
) -> Result<usize, Error> {
    let waiting = store::hosting::unclaimed_expired(conn, now).await?;
    for job in &waiting {
        let device = job.asked.machine.ok_or(Error::Unreadable)?;
        let end = lifecycle::orphan(job, now);
        store::save(conn, &end).await?;
        let at = (super::trail::HUB_ADDRESS, now);
        super::trail::attempt_ended(conn, &end, (device, "orphan"), at).await?;
    }
    Ok(waiting.len())
}
