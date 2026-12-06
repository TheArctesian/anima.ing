//! Device work has one attempt. The typed lease receipt is separate from job output.

use chrono::{DateTime, Utc};
use daemon_core::wire::{WorkReport, WorkState};

use super::{Job, Refusal, State, lease, past_limit, release};
use crate::ids::DeviceId;

pub(in crate::work::jobs) fn reported(
    job: &Job,
    node: DeviceId,
    report: &WorkReport,
    now: DateTime<Utc>,
) -> Result<Job, Refusal> {
    if job.holder != Some(node)
        || job.attempt != report.attempt
        || !job.state.is_held()
        || lease::ended(job.lease_ends_at, now)
        || past_limit(job, now, 0)
    {
        return Err(Refusal::NotHolder);
    }
    let state = match (job.state, report.state) {
        (State::Claimed | State::Preparing, WorkState::Preparing) => State::Preparing,
        (State::Claimed | State::Preparing | State::Running, WorkState::Running) => State::Running,
        (State::Preparing | State::Running, WorkState::Done) => State::Done,
        (
            State::Claimed | State::Preparing | State::Running,
            WorkState::Failed | WorkState::Refused,
        ) => State::Failed,
        (State::Claimed | State::Preparing | State::Running, WorkState::Stopped) => State::Stopped,
        _ => return Err(Refusal::Malformed),
    };
    let mut next = Job {
        state,
        changed_at: now,
        ..job.clone()
    };
    if state.is_final() {
        release(&mut next);
        next.ended_at = Some(now);
        if state != State::Done {
            next.reason = Some("device work failed".to_owned());
        }
    } else {
        next.lease_ends_at = Some(lease::end(now));
    }
    Ok(next)
}
