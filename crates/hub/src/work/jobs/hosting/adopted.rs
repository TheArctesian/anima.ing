//! Queue an `adopted_apply` for a person (K10 Section 6.4.7, OD-NEW-h16adopt). The hub checks only
//! its own rules; the machine decides from its settings whether the project is adopted.
use chrono::{DateTime, Utc};
use daemon_core::wire::{AdoptedApply, Limits, WorkKind, WorkOs, WorkType};

use super::{super::Target, Error, Job, NewJob, admit, ended, queued, store, trail};
use crate::{fleet::events, ids::DeviceId};

/// The most seconds of an `adopted_apply` (K10 Section 7).
const ADOPTED_SECONDS: u64 = 1800;

/// Queue an up, stop or restart of an adopted project on the named machine, for a login, a browser
/// session or the token of the `anima` command; never an API key (K10 Section 6.4.12).
///
/// # Errors
/// A wrong actor, `pull` without `up`, a project of Anima, a duplicate, or a storage failure.
pub async fn enqueue_adopted_apply(
    queue: super::super::Queue<'_>,
    (device, work): (DeviceId, &AdoptedApply),
    (asker, now): (super::super::Asker, DateTime<Utc>),
) -> Result<Job, Error> {
    use events::TokenKind;
    if !matches!(
        asker.0.actor.token(),
        Some(TokenKind::Login | TokenKind::Browser | TokenKind::CommandLine)
    ) {
        return Err(Error::Invalid(
            "an adopted project needs an operator session",
        ));
    }
    if !work.permitted() {
        return Err(Error::Invalid(
            "pull is only with up, and a project of Anima is not adopted",
        ));
    }
    let parameters = serde_json::to_value(work).map_err(|_| Error::Unreadable)?;
    let mut tx = queue.db.begin().await?;
    let outcome = async {
        let job = queued(adopted_job(device, parameters), now);
        admit(&mut tx, &job, &asker.0, now).await?;
        store::insert(&mut tx, &job, None).await?;
        trail::queued(&mut tx, &job, asker, now).await?;
        Ok(job)
    }
    .await;
    ended(tx, outcome).await
}

fn adopted_job(device: DeviceId, parameters: serde_json::Value) -> NewJob {
    NewJob {
        work_type: WorkType::AdoptedApply,
        kind: WorkKind::Host,
        os: Some(WorkOs::Linux),
        architecture: None,
        project: None,
        target: Target::Host,
        limits: Limits {
            seconds: ADOPTED_SECONDS,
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
    let work = serde_json::from_value::<AdoptedApply>(job.parameters.clone())
        .ok()
        .filter(AdoptedApply::permitted);
    if job.machine.is_none()
        || job.project.is_some()
        || job.os.is_some_and(|os| os != WorkOs::Linux)
        || job.architecture.is_some()
        || job.target != Target::Host
        || !job.secrets.is_empty()
        || job.limits.seconds > ADOPTED_SECONDS
        || work.is_none()
    {
        return Err(Error::Invalid(
            "the adopted apply must name one machine and one project that Anima did not install",
        ));
    }
    Ok(())
}
