//! The K10 shape of each host work item before it is queued (K10 Section 4).
use daemon_core::wire::{ApplicationRemove, ContainerAction, WorkOs, WorkType};

use super::REMOVE_SECONDS;
use crate::work::jobs::{Error, NewJob, Target};

pub(in crate::work::jobs) fn validate(job: &NewJob) -> Result<(), Error> {
    if job.work_type == WorkType::ApplicationRemove {
        return validate_removal(job);
    }
    if job.work_type == WorkType::DockerPrune {
        return super::prune::validate(job);
    }
    if job.work_type == WorkType::ApplicationBack {
        return super::back::validate(job);
    }
    if job.work_type == WorkType::AdoptedApply {
        return super::adopted::validate(job);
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
