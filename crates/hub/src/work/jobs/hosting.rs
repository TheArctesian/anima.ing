//! K10 admission and dispatch for an exact container action on one enrolled machine.
mod adopted;
mod back;
mod prune;
mod shape;

pub use adopted::enqueue_adopted_apply;
pub use back::enqueue_application_back;
pub use prune::enqueue_docker_prune;
pub(super) use shape::validate;

use chrono::{DateTime, Utc};
use daemon_core::wire::{
    ApplicationRemove, Claim, ContainerAction, HostWork, Lease, Limits, Switch, WorkKind, WorkOs,
    WorkType,
};
use sqlx::PgConnection;

use super::{
    Claimed, Error, HostMarks, Job, Machine, NewJob, State, Target, ended, lifecycle, queued,
    store, trail,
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
        store::history::binding::stamp(&mut tx, &job, (removal.application, device)).await?;
        store::configuration::stamp(&mut tx, &job, (removal.application, device)).await?;
        trail::queued(&mut tx, &job, asker, now).await?;
        Ok(job)
    }
    .await;
    ended(tx, outcome).await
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
        // The `anima` command may ask for an adopted project (R-823).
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
                    | WorkType::ApplicationBack
                    | WorkType::ApplicationRemove
                    | WorkType::DockerPrune
                    | WorkType::AdoptedApply
                    | WorkType::ApplicationAdmission
                    | WorkType::CatalogueOverrideApply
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
    (machine, occupied, claim, marks): (&Machine, bool, &Claim, HostMarks),
    (client, now): (ClientAddr, DateTime<Utc>),
) -> Result<Option<Claimed>, Error> {
    let allow_mutation = !occupied && !machine.off_by_operator;
    let Some(chosen) =
        store::hosting::next(conn, machine.device, (claim, allow_mutation, true, now)).await?
    else {
        return Ok(None);
    };
    let chosen = if chosen.asked.work_type.is_catalogue_override()
        && !super::catalogue_overrides::fit_claim(conn, &chosen, now).await?
    {
        let ordinary =
            store::hosting::next(conn, machine.device, (claim, allow_mutation, false, now)).await?;
        let Some(ordinary) = ordinary else {
            return Ok(None);
        };
        ordinary
    } else {
        chosen
    };
    if chosen.asked.work_type == WorkType::ApplicationBack
        && !store::history::binding::lock_rollback_dispatch(conn, &chosen, machine.device).await?
    {
        return Ok(None);
    }
    let job = lifecycle::claimed(&chosen, machine.device, now);
    store::save(conn, &job).await?;
    super::trail::host_started(conn, &job, (machine.device, client, now)).await?;
    super::repository_source::claimed(conn, &job, machine.device).await?;
    let configuration =
        store::configuration::at_claim(conn, &job, (machine.device, marks.configuration_v1))
            .await?;
    // K10 Section 6.4.6: only a claimant that can cancel gets the mark, and the stop `cancel`.
    let cancel = marks.cancel_v1 && job.asked.work_type == WorkType::ApplicationApply;
    if cancel {
        store::hosting::cancel::offered(conn, &job).await?;
    }
    Ok(Some(Claimed::Host(Box::new(wire_item(
        &job,
        (configuration, cancel),
    )))))
}

fn wire_item(job: &Job, (configuration, cancel): (bool, bool)) -> HostWork {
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
        application_configuration_v1: configuration,
        application_apply_cancel_v1: cancel,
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
