//! The cancel of an `application_apply` (K10 Section 6.4.6, HOST-070): before the stop of its
//! project the machine changes nothing, and after it the hub refuses the cancel. The hub sends
//! the stop `cancel` only to a holder that was offered the item with `applicationApplyCancelV1`.
//! The cancel of a held apply is kept with that offer, never in `jobs.stop_reason` (ROL-034).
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
    /// The machine that holds the apply cannot cancel it: its daemon or its applications program
    /// is older than K10 version 0.13.
    NotCancellable,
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

/// What the hub knows of an apply beside its row: the steps of its log, whether the holder of
/// its attempt can cancel it, and whether the operator asked that cancel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    pub steps: Steps,
    pub holder_cancels: bool,
    pub cancel_asked: bool,
}

/// The apply as it is after a cancel, and the refusal of the hub, if any.
pub struct Cancel {
    pub job: Job,
    pub facts: Facts,
    pub refusal: Option<CancelRefusal>,
}

/// What became of the cancel of `job`. None when no cancel was asked, and when the apply ended
/// after the machine refused it: the hub keeps no stop of an apply that ended.
#[must_use]
pub fn cancel_state(job: &Job, facts: Facts) -> Option<CancelState> {
    match job.state {
        State::Stopped if job.reason.as_deref() == Some(CANCELLED) => Some(CancelState::Cancelled),
        state if state.is_held() && job.stop.is_none() && facts.cancel_asked => {
            Some(if facts.steps.project_stopped {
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
pub fn cancellable(job: &Job, facts: Facts) -> bool {
    refusal(job, facts).is_none() && !facts.cancel_asked
}

fn refusal(job: &Job, facts: Facts) -> Option<CancelRefusal> {
    if job.state.is_final() || job.stop.is_some() {
        Some(CancelRefusal::Ended)
    } else if facts.steps.project_stopped {
        Some(CancelRefusal::ProjectStopped)
    } else if job.state.is_held() && !facts.holder_cancels {
        Some(CancelRefusal::NotCancellable)
    } else {
        None
    }
}

/// An apply that waits ends at once with the cause `cancelled`.
fn ended_waiting(job: &Job, now: DateTime<Utc>) -> Job {
    Job {
        state: State::Stopped,
        reason: Some(CANCELLED.to_owned()),
        ended_at: Some(now),
        changed_at: now,
        ..job.clone()
    }
}

/// The stop that the hub answers to the holder of `job`: its stop of Section 7, else `cancel`
/// when the operator asked the cancel of its attempt.
///
/// # Errors
/// `Database` when the offer cannot be read.
pub(in crate::work::jobs) async fn stop_of(
    conn: &mut PgConnection,
    job: &Job,
) -> Result<Option<StopReason>, Error> {
    if job.stop.is_some()
        || !job.state.is_held()
        || job.asked.work_type != WorkType::ApplicationApply
    {
        return Ok(job.stop);
    }
    let offer = store::hosting::cancel::offer_of(conn, job).await?;
    Ok(offer.asked.then_some(StopReason::Cancel))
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
    let facts = facts_in(conn, &job).await?;
    if let Some(refusal) = refusal(&job, facts) {
        let refusal = Some(refusal);
        return Ok(Some(Cancel {
            job,
            facts,
            refusal,
        }));
    }
    let (job, changed) = if job.state == State::Queued {
        let next = ended_waiting(&job, now);
        store::save(conn, &next).await?;
        (next, true)
    } else {
        let kept = store::hosting::cancel::ask(conn, &job, now).await?;
        (job, kept)
    };
    if changed {
        trail::stop_asked(conn, &job, StopReason::Cancel, (asker, now)).await?;
    }
    let facts = Facts {
        cancel_asked: job.state.is_held(),
        ..facts
    };
    Ok(Some(Cancel {
        job,
        facts,
        refusal: None,
    }))
}

async fn facts_in(conn: &mut PgConnection, job: &Job) -> Result<Facts, Error> {
    let offer = store::hosting::cancel::offer_of(conn, job).await?;
    Ok(Facts {
        steps: Steps::of(&store::log_of(conn, job.id).await?),
        holder_cancels: offer.holder_cancels,
        // The attempt of an apply that waits again is over: a new claim makes a new attempt.
        cancel_asked: offer.asked && job.state.is_held(),
    })
}

/// The steps of the apply `job`, and whether its holder can cancel it.
///
/// # Errors
/// `Database` when the log or the mark cannot be read.
pub async fn application_apply_facts(db: &PgPool, job: &Job) -> Result<Facts, Error> {
    let mut conn = db.acquire().await?;
    facts_in(&mut conn, job).await
}
