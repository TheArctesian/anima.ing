//! Queue `application_back` (K10 Section 6.4.9; HOST-032): one application that Anima installed
//! back to its kept version. A login, a browser session, an API key and an MCP tool may ask
//! (K10 Section 6.4.12): it pulls nothing and deletes nothing.
use chrono::{DateTime, Utc};
use daemon_core::wire::{ApplicationBack, Limits, WorkKind, WorkOs, WorkType};

use super::{
    super::{Error, Job, NewJob, Target, ended, queued, store, trail},
    admit,
};
use crate::ids::DeviceId;

/// The most seconds of an `application_back` (K10 Section 4).
const BACK_SECONDS: u64 = 600;

/// Queue the way back of a managed application on the machine it is bound to.
///
/// # Errors
/// An unknown application, a way back with data (K10 Section 6.4.9), a duplicate or throttled
/// submission, or a storage failure.
pub async fn enqueue_application_back(
    queue: super::super::Queue<'_>,
    back: ApplicationBack,
    (asker, now): (super::super::Asker, DateTime<Utc>),
) -> Result<Job, Error> {
    let parameters = serde_json::to_value(back).map_err(|_| Error::Unreadable)?;
    let mut tx = queue.db.begin().await?;
    let outcome = async {
        let (device, generation) =
            store::history::binding::rollback_target(&mut tx, back.application).await?;
        let requested = back_job(device, parameters);
        validate(&requested)?;
        let job = queued(requested, now);
        admit(&mut tx, &job, &asker.0, now).await?;
        store::history::binding::lock_rollback_target(
            &mut tx,
            back.application,
            device,
            generation,
        )
        .await?;
        store::insert(&mut tx, &job, None).await?;
        store::history::binding::stamp(&mut tx, &job, (back.application, device)).await?;
        store::configuration::stamp(&mut tx, &job, (back.application, device)).await?;
        trail::queued(&mut tx, &job, asker, now).await?;
        Ok(job)
    }
    .await;
    ended(tx, outcome).await
}

fn back_job(device: DeviceId, parameters: serde_json::Value) -> NewJob {
    NewJob {
        work_type: WorkType::ApplicationBack,
        kind: WorkKind::Host,
        os: None,
        architecture: None,
        project: None,
        target: Target::Host,
        limits: Limits {
            seconds: BACK_SECONDS,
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

pub(in crate::work::jobs) fn validate(job: &NewJob) -> Result<(), Error> {
    let back = serde_json::from_value::<ApplicationBack>(job.parameters.clone())
        .ok()
        .filter(|back| !back.application.is_nil() && !back.data);
    if job.machine.is_none()
        || job.project.is_some()
        || job.os.is_some_and(|os| os != WorkOs::Linux)
        || job.architecture.is_some()
        || job.target != Target::Host
        || !job.secrets.is_empty()
        || job.limits.seconds > BACK_SECONDS
        || back.is_none()
    {
        return Err(Error::Invalid(
            "the way back must name one machine and one application",
        ));
    }
    Ok(())
}
