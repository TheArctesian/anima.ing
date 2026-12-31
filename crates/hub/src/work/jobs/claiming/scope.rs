//! Which part of a machine a claim speaks for (K10 Section 4). A daemon that is not on Anima OS
//! sends the claims for container work, for model work and for runners from separate tasks, so
//! the silence of one of them says nothing of the work of the others.
use chrono::TimeDelta;
use daemon_core::wire::{Claim, Switch, WorkKind, WorkType};

use crate::work::jobs::model_work;

/// How long the hub remembers that a machine offered container work.
pub(in crate::work::jobs) const HOSTING_KEPT: TimeDelta = TimeDelta::minutes(2);

/// A claim for container work only leaves the builds and the runners of the machine as they are.
pub(in crate::work::jobs) fn covers_jobs(claim: &Claim) -> bool {
    !claim.kinds.iter().all(|kind| *kind == WorkKind::Host)
}

/// The model claim and the runner claim always have `applications` off.
pub(in crate::work::jobs) fn covers_hosting(claim: &Claim) -> bool {
    let runner =
        !claim.types.is_empty() && claim.types.iter().all(|kind| *kind == WorkType::Runner);
    claim.applications == Switch::On || !(runner || model_work::exclusive(claim))
}
