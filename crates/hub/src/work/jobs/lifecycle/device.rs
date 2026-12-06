//! Device work has one attempt. The typed lease receipt is separate from job output.

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{WorkReport, WorkState};

use super::{Job, Refusal, State, lease, release};
use crate::ids::DeviceId;

pub(in crate::work::jobs) fn reported(
    job: &Job,
    node: DeviceId,
    report: &WorkReport,
    now: DateTime<Utc>,
) -> Result<Job, Refusal> {
    let hard_end = job
        .claimed_at
        .and_then(|claimed| {
            let seconds = i64::try_from(job.asked.limits.seconds).ok()?;
            claimed.checked_add_signed(TimeDelta::try_seconds(seconds)?)
        })
        .ok_or(Refusal::NotHolder)?;
    if job.holder != Some(node)
        || job.attempt != report.attempt
        || !job.state.is_held()
        || lease::ended(job.lease_ends_at, now)
        || hard_end <= now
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
        next.lease_ends_at = Some(lease::end(now).min(hard_end));
    }
    Ok(next)
}
