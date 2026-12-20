//! The pure rules of a job (K10 Sections 4, 5 and 7).

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{
    ADMISSION_REPORT_SECONDS, MAX_LOG_PART_BYTES, StopReason, WorkKind, WorkReport, WorkResult,
    WorkState, WorkType,
};

use super::{
    model::{Job, State},
    results,
};
use crate::{
    clock::lease::{self, Lost},
    ids::DeviceId,
};

pub(super) const STOPPED_REASON: &str = "machine stopped 3 times";

/// A JIT configuration is for one use.
pub(super) const RUNNER_LOST_REASON: &str = "machine stopped; a runner job has one attempt";

pub(super) const EXPIRED_REASON: &str = "expired";

/// How long after `limits.seconds` the hub ends an attempt that is not final (SF-011).
const OVERTIME: TimeDelta = TimeDelta::minutes(5);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    NotHolder,
    Malformed,
}

fn lease_end(kind: WorkType, now: DateTime<Utc>) -> DateTime<Utc> {
    if kind == WorkType::ApplicationAdmission {
        now + TimeDelta::seconds(
            i64::try_from(ADMISSION_REPORT_SECONDS).expect("small K10 interval"),
        )
    } else {
        lease::end(now)
    }
}

pub(super) fn claimed(job: &Job, device: DeviceId, now: DateTime<Utc>) -> Job {
    Job {
        state: State::Claimed,
        attempt: job.attempt.saturating_add(1),
        holder: Some(device),
        last_device: Some(device),
        lease_ends_at: Some(lease_end(job.asked.work_type, now)),
        claimed_at: Some(now),
        stop: None,
        changed_at: now,
        ..job.clone()
    }
}

/// The diagram of K10 Section 7. The same state is a report that only holds the lease.
const fn permitted(from: State, to: WorkState) -> bool {
    let from = match from {
        State::Claimed => WorkState::Claimed,
        State::Preparing => WorkState::Preparing,
        State::Running => WorkState::Running,
        State::Finishing => WorkState::Finishing,
        State::Queued | State::Done | State::Failed | State::Stopped => return false,
    };
    from.may_become(to)
}

/// The log part is not applied here: see [`log_fits`].
pub(super) fn reported(
    job: &Job,
    device: DeviceId,
    report: &WorkReport,
    now: DateTime<Utc>,
) -> Result<Job, Refusal> {
    let host = job.asked.kind == WorkKind::Host;
    let holds = job.holder == Some(device)
        && job.attempt == report.attempt
        && job.state.is_held()
        && if host && job.asked.work_type != WorkType::ApplicationAdmission {
            !overdue(job, now)
        } else {
            !lease::ended(job.lease_ends_at, now)
        };
    if !holds || !permitted(job.state, report.state) {
        return Err(Refusal::NotHolder);
    }
    if report.state.is_final() != report.result.is_some()
        || !progress_fits(job, report)
        || (host
            && report
                .log
                .as_ref()
                .is_some_and(|part| !apply_lines(job.asked.work_type, &part.text)))
    {
        return Err(Refusal::Malformed);
    }
    // Only codes of the fixed lists are kept: a result is never text of the machine.
    let result = match &report.result {
        Some(sent) if host => {
            Some(results::for_host_job(sent, report.state, job).ok_or(Refusal::Malformed)?)
        }
        Some(sent) => Some(results::checked(sent, job.asked.kind).ok_or(Refusal::Malformed)?),
        None => None,
    };
    let Some(state) = reported_state(report.state, host) else {
        return Ok(refused(job, device, result.as_ref(), now));
    };
    let mut next = Job {
        state,
        changed_at: now,
        ..job.clone()
    };
    if state.is_final() {
        release(&mut next);
        next.reason = result.as_ref().and_then(|result| result.cause.clone());
        next.result = result;
        next.ended_at = Some(now);
    } else {
        if job.asked.work_type != WorkType::ApplicationAdmission {
            next.lease_ends_at = Some(lease::end(now));
        }
        next.progress = report.progress.or(job.progress);
        if host && replaceable(next.stop) && past_limit(job, now, 0) {
            next.stop = Some(StopReason::Expired);
        }
    }
    Ok(next)
}

/// Whether the `progress` of a report is absent, or is that of a running `model_pull` with no
/// more bytes than its total (K11 Section 3).
fn progress_fits(job: &Job, report: &WorkReport) -> bool {
    report.progress.is_none_or(|progress| {
        job.asked.work_type == WorkType::ModelPull
            && report.state == WorkState::Running
            && progress.bytes <= progress.total_bytes
    })
}

pub(super) fn reported_state(state: WorkState, host: bool) -> Option<State> {
    if host && state == WorkState::Refused {
        Some(State::Failed)
    } else {
        State::reported(state)
    }
}

fn release(job: &mut Job) {
    job.holder = None;
    job.lease_ends_at = None;
    job.stop = None;
}

/// The job that `device` refused: back in the queue, and not for that machine again. A refusal
/// is not an attempt that was lost (K10 Section 5).
///
/// A model item is for one machine, as a container item is (K10 Section 5): it ends, failed,
/// with the cause as its reason. Only `policy` and `switch_off`, which change with the time,
/// put it back in the queue for the same machine.
fn refused(job: &Job, device: DeviceId, result: Option<&WorkResult>, now: DateTime<Utc>) -> Job {
    if job.asked.kind == WorkKind::Model {
        let cause = result.and_then(|result| result.cause.as_deref());
        if matches!(cause, Some("policy" | "switch_off")) {
            return queued_again(job, now);
        }
        let mut next = failed(job, cause.unwrap_or(results::UNKNOWN_CAUSE), now);
        next.result = result.cloned();
        return next;
    }
    let mut next = queued_again(job, now);
    if !next.refused_by.contains(&device) {
        next.refused_by.push(device);
    }
    next
}

fn queued_again(job: &Job, now: DateTime<Utc>) -> Job {
    let mut next = Job {
        state: State::Queued,
        claimed_at: None,
        changed_at: now,
        ..job.clone()
    };
    release(&mut next);
    next
}

fn failed(job: &Job, reason: &str, now: DateTime<Utc>) -> Job {
    let mut next = Job {
        state: State::Failed,
        reason: Some(reason.to_owned()),
        ended_at: Some(now),
        changed_at: now,
        ..job.clone()
    };
    release(&mut next);
    next
}

/// A `build` fails the third time; a `runner` has no second attempt (K10 Section 7).
pub(super) fn lease_lost(job: &Job, now: DateTime<Utc>) -> Job {
    if job.asked.work_type == WorkType::Runner {
        return failed(job, RUNNER_LOST_REASON, now);
    }
    match lease::lost(job.lost) {
        Lost::Again(lost) => Job {
            lost,
            ..queued_again(job, now)
        },
        Lost::Failed(lost) => Job {
            lost,
            ..failed(job, STOPPED_REASON, now)
        },
    }
}

/// The answer to its claim was lost, so no lease counts as lost (SF-011).
pub(super) fn answer_lost(job: &Job, now: DateTime<Utc>) -> Job {
    if job.asked.kind == WorkKind::Host {
        orphan(job, now)
    } else {
        queued_again(job, now)
    }
}

pub(super) fn orphan(job: &Job, now: DateTime<Utc>) -> Job {
    failed(job, "orphan", now)
}

pub(super) fn overdue(job: &Job, now: DateTime<Utc>) -> bool {
    job.state.is_held() && past_limit(job, now, OVERTIME.num_seconds())
}

fn past_limit(job: &Job, now: DateTime<Utc>, grace: i64) -> bool {
    let limit = i64::try_from(job.asked.limits.seconds).unwrap_or(i64::MAX);
    let most = limit.saturating_add(grace);
    job.claimed_at
        .is_some_and(|since| now.signed_duration_since(since).num_seconds() >= most)
}

pub(super) fn expired(job: &Job, now: DateTime<Utc>) -> Job {
    let mut next = Job {
        state: State::Stopped,
        reason: Some(EXPIRED_REASON.to_owned()),
        ended_at: Some(now),
        changed_at: now,
        ..job.clone()
    };
    release(&mut next);
    next
}

/// A held job gets the stop in the next answer to its holder.
pub(super) fn stop_asked(job: &Job, reason: StopReason, now: DateTime<Utc>) -> Option<Job> {
    match job.state {
        State::Queued => Some(Job {
            state: State::Stopped,
            reason: Some(reason.as_str().to_owned()),
            ended_at: Some(now),
            changed_at: now,
            ..job.clone()
        }),
        state if state.is_held() => Some(Job {
            stop: if replaceable(job.stop) {
                Some(reason)
            } else {
                job.stop
            },
            ..job.clone()
        }),
        _ => None,
    }
}

/// The hub keeps the first stop of a job, but a later stop of a different reason replaces a
/// cancel: the holder may have dropped the cancel after the step `start` (K10 Section 7).
fn replaceable(stop: Option<StopReason>) -> bool {
    stop.is_none_or(|stop| stop == StopReason::Cancel)
}

pub(super) fn log_fits(job: &Job, from: u64, bytes: usize) -> bool {
    from == job.log_end && bytes <= MAX_LOG_PART_BYTES
}

/// The steps that an `application_apply` may name in its log (K10 Section 7, container types).
/// `start` is the step of a daemon of version 0.13 when the program begins the stop of the
/// project (Section 6.4.6, HOST-070).
const APPLY_STEPS: [&str; 5] = [
    "fetch_files",
    "stage",
    "pull_and_start",
    "start",
    "check_health",
];

/// The step `code` of the fixed list, or none.
pub(super) fn apply_step(code: &str) -> Option<&'static str> {
    APPLY_STEPS.iter().copied().find(|step| *step == code)
}

/// Whether a log part of a host item holds only the lines of an `application_apply`: a fixed
/// step, or a line of the redacted Docker output of a failed apply (K10 Section 7,
/// R-819). The hub cleans and redacts each line again when it stores it.
pub(super) fn apply_lines(work_type: WorkType, text: &str) -> bool {
    work_type == WorkType::ApplicationApply
        && text.ends_with('\n')
        && text.lines().all(|line| {
            line.starts_with("application_apply output: ")
                || line
                    .strip_prefix("application_apply step=")
                    .is_some_and(|step| APPLY_STEPS.contains(&step))
        })
}
