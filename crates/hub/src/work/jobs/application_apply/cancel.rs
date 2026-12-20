//! The cancel of an `application_apply` (K10 Section 6.4.6, HOST-070): before the stop of its
//! project the machine changes nothing, and after it the hub refuses the cancel.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql Enum derive generates async trait impls"
)]

use async_graphql::Enum;
use chrono::{DateTime, Utc};
use daemon_core::wire::{StopReason, WorkType};
use sqlx::{PgConnection, PgPool};

use crate::ids::JobId;

use super::super::{Asker, Error, Job, Queue, State, ended, lifecycle, store, trail};

/// The reason of an apply that a cancel ended with no change (K10 Section 7).
pub const CANCELLED: &str = "cancelled";

/// The steps after which the project of the apply has stopped: a cancel is refused.
const PROJECT_STOPPED: [&str; 2] = ["start", "check_health"];

/// What became of the cancel of an apply (K1 `ApplicationApplyCancelState`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "ApplicationApplyCancelState")]
pub enum CancelState {
    /// The machine holds the apply, and the hub tells it to cancel.
    Asked,
    /// The machine began the stop of the project before it read the cancel.
    Refused,
    /// The apply ended with no change on the machine.
    Cancelled,
}

/// Why the hub refused a cancel; it changed nothing (K1 `ApplicationApplyCancelRefusal`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
#[graphql(name = "ApplicationApplyCancelRefusal")]
pub enum CancelRefusal {
    /// The apply ended, or the hub already stops it for another reason.
    Ended,
    /// The machine began the stop of the project (the step `start` or `check_health`).
    ProjectStopped,
}

/// The steps that the machine wrote to the log of an apply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Steps {
    /// The last step, a code of the fixed list of K10 Section 7.
    pub last: Option<&'static str>,
    /// The project of the apply has stopped.
    pub project_stopped: bool,
}

impl Steps {
    #[must_use]
    pub fn of(log: &str) -> Self {
        let mut steps = Self::default();
        let codes = log
            .lines()
            .filter_map(|line| line.strip_prefix("application_apply step="))
            .filter_map(lifecycle::apply_step);
        for code in codes {
            steps.last = Some(code);
            steps.project_stopped |= PROJECT_STOPPED.contains(&code);
        }
        steps
    }
}

/// The apply as it is after a cancel, and the refusal of the hub, if any.
pub struct Cancel {
    pub job: Job,
    pub steps: Steps,
    pub refusal: Option<CancelRefusal>,
}

/// What became of the cancel of `job`. None when no cancel was asked, and when the apply ended
/// after the machine refused it: the hub keeps no stop of an apply that ended.
#[must_use]
pub fn cancel_state(job: &Job, steps: Steps) -> Option<CancelState> {
    match job.state {
        State::Stopped if job.reason.as_deref() == Some(CANCELLED) => Some(CancelState::Cancelled),
        state if state.is_held() && job.stop == Some(StopReason::Operator) => {
            Some(if steps.project_stopped {
                CancelState::Refused
            } else {
                CancelState::Asked
            })
        }
        _ => None,
    }
}

/// Whether a cancel of `job` would cancel it now.
#[must_use]
pub fn cancellable(job: &Job, steps: Steps) -> bool {
    refusal(job, steps).is_none() && job.stop.is_none()
}

fn refusal(job: &Job, steps: Steps) -> Option<CancelRefusal> {
    let other_stop = job.stop.is_some_and(|stop| stop != StopReason::Operator);
    if job.state.is_final() || other_stop {
        Some(CancelRefusal::Ended)
    } else if steps.project_stopped {
        Some(CancelRefusal::ProjectStopped)
    } else {
        None
    }
}

/// An apply that waits ends at once; one that a machine holds gets the stop `operator`, which
/// its daemon reads as a cancel.
pub(in crate::work::jobs) fn asked(job: &Job, now: DateTime<Utc>) -> Job {
    if job.state == State::Queued {
        Job {
            state: State::Stopped,
            reason: Some(CANCELLED.to_owned()),
            ended_at: Some(now),
            changed_at: now,
            ..job.clone()
        }
    } else {
        Job {
            stop: Some(StopReason::Operator),
            ..job.clone()
        }
    }
}

/// Cancel the `application_apply` `id`. None for an unknown apply; a refusal changes nothing.
///
/// # Errors
/// `Database` or `Events` when the change cannot be written; nothing is changed then.
pub async fn cancel_application_apply(
    queue: Queue<'_>,
    id: JobId,
    asker: Asker,
    now: DateTime<Utc>,
) -> Result<Option<Cancel>, Error> {
    let mut tx = queue.db.begin().await?;
    let outcome = cancel_in(&mut tx, id, asker, now).await;
    ended(tx, outcome).await
}

async fn cancel_in(
    conn: &mut PgConnection,
    id: JobId,
    asker: Asker,
    now: DateTime<Utc>,
) -> Result<Option<Cancel>, Error> {
    let Some(job) = store::job_locked(conn, id).await? else {
        return Ok(None);
    };
    if job.asked.work_type != WorkType::ApplicationApply {
        return Ok(None);
    }
    let steps = Steps::of(&store::log_of(conn, id).await?);
    if let Some(refusal) = refusal(&job, steps) {
        let refusal = Some(refusal);
        return Ok(Some(Cancel {
            job,
            steps,
            refusal,
        }));
    }
    let next = asked(&job, now);
    if next.stop != job.stop || next.state != job.state {
        store::save(conn, &next).await?;
        trail::stop_asked(conn, &next, StopReason::Operator, (asker, now)).await?;
    }
    Ok(Some(Cancel {
        job: next,
        steps,
        refusal: None,
    }))
}

/// The steps of the apply `id`.
///
/// # Errors
/// `Database` when the log cannot be read.
pub async fn application_apply_steps(db: &PgPool, id: JobId) -> Result<Steps, Error> {
    let mut conn = db.acquire().await?;
    Ok(Steps::of(&store::log_of(&mut conn, id).await?))
}
