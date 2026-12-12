//! Queue `docker_prune` (HOST-023): the clean-up of one machine, for an operator session only.
use chrono::{DateTime, Utc};
use daemon_core::wire::{DockerPrune, WorkOs, WorkType};

use super::{
    super::{Error, Job, NewJob, Target},
    REMOVE_SECONDS, removal_job,
};
use crate::{fleet::events, ids::DeviceId};

/// Queue the clean-up of a machine (HOST-023), for an operator session: it removes things, so no
/// API key and no MCP tool queues it (K10 Section 6.4.12).
///
/// # Errors
/// A wrong actor, an unknown machine, a duplicate, or a storage failure.
pub async fn enqueue_docker_prune(
    queue: super::super::Queue<'_>,
    (device, prune): (DeviceId, &DockerPrune),
    (asker, now): (super::super::Asker, DateTime<Utc>),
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
    super::super::enqueue(queue, job, asker, now).await
}

pub(super) fn validate(job: &NewJob) -> Result<(), Error> {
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
