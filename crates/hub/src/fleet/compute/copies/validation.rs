//! The validation of a copy and the list of the combinations (task L1-8; K11 Section 11; CMP-006, RTC-007,
//! PULL-011). A validation is a `model_measure` with the probe `text_short` on the server of the machine that holds
//! the copy ready. The hub records the server and its runtime when it asks, and derives the state from the job: a
//! copy validated on one runtime, version and backend reads as `downloaded` when its server now runs another.

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use daemon_core::model_work::names::{Probe, Word};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::super::library::Format;
use super::loads::{Load, LoadState};
use super::model::{RuntimeRelease, Status, Validation};
use super::{Copy, CopyState, Error, Listed, actor_of, order, rules, runtimes, store};
use crate::{
    ids::{CopyId, DeviceId, JobId},
    work::jobs::{self, Asker, Job},
};

/// The last validation of each copy and the runtime of each server now.
pub(super) struct Checks {
    validations: HashMap<CopyId, Validation>,
    runtimes: HashMap<(DeviceId, Uuid), RuntimeRelease>,
}

impl Checks {
    pub(super) async fn read(conn: &mut PgConnection) -> Result<Self, Error> {
        let validations = store::validations(&mut *conn).await?;
        let runtimes = store::runtimes(&mut *conn).await?;
        Ok(Self {
            validations: validations
                .into_iter()
                .map(|validation| (validation.copy, validation))
                .collect(),
            runtimes: runtimes
                .into_iter()
                .map(|(device, entry)| ((device, entry.server), entry.release))
                .collect(),
        })
    }

    /// The jobs of the validations.
    pub(super) fn jobs(&self) -> impl Iterator<Item = JobId> + '_ {
        self.validations.values().map(|validation| validation.job)
    }

    /// The validation of the copy as it is now: none for a copy pulled again after it.
    pub(super) fn of(&self, copy: &Copy) -> Option<&Validation> {
        self.validations
            .get(&copy.id)
            .filter(|validation| validation.pull_job == copy.pull_job)
    }

    /// Check the active server too. A worker cannot inherit another server's
    /// probe, even if both servers still appear in the same report.
    pub(super) fn listed(
        &self,
        (copy, status): (Copy, Status),
        jobs: &[Job],
        active: Option<Uuid>,
    ) -> Listed {
        let current = |server| self.runtimes.get(&(copy.device, server));
        let worker = active.and_then(current).and_then(runtimes::private_worker);
        let status = if let Some(validation) = self.of(&copy) {
            let measure = jobs.iter().find(|job| job.id == validation.job);
            let release = validation.release.as_ref();
            let changed = rules::changed(release, current(validation.server))
                || (active.is_some_and(|id| id != validation.server)
                    && (worker.is_some() || release.and_then(runtimes::private_worker).is_some()));
            rules::validated(status, measure, changed)
        } else if worker.is_some() && status.state == CopyState::Validated {
            Status {
                state: CopyState::Downloaded,
                reason: Some(rules::RUNTIME_CHANGED.to_owned()),
                progress: None,
            }
        } else {
            status
        };
        Listed {
            copy,
            status,
            worker,
        }
    }
}

/// A copy, the runtime of the server that validated it or validates it, and its state (RTC-007).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Combination {
    pub copy: Copy,
    pub release: Option<RuntimeRelease>,
    pub state: CopyState,
    /// When the machine reported the correct answer; `None` until then and after a failure.
    pub validated_at: Option<DateTime<Utc>>,
}

/// Each copy that a validation was asked for, in the order of the machine, the model and the tag.
///
/// # Errors
/// `Database`, `Jobs` or `Unreadable` when a record cannot be read.
pub async fn combinations(db: &PgPool) -> Result<Vec<Combination>, Error> {
    let listed = super::list(db).await?;
    let mut conn = db.acquire().await?;
    let checks = Checks::read(&mut conn).await?;
    let ids: Vec<_> = checks.jobs().collect();
    let found = jobs::jobs_of(&mut conn, &ids).await?;
    Ok(listed
        .into_iter()
        .filter_map(|listed| {
            let validation = checks.of(&listed.copy)?;
            let measure = found.iter().find(|job| job.id == validation.job);
            let validated_at = measure
                .filter(|job| rules::succeeded(job))
                .and_then(|job| job.ended_at);
            Some(Combination {
                release: validation.release.clone(),
                state: listed.status.state,
                validated_at,
                copy: listed.copy,
            })
        })
        .collect())
}

/// Asks the machine of the copy to validate it on the server that holds it ready, at `now`, in the caller's
/// transaction (`model_measure` with `text_short`, PULL-011). `loads` are the loads of the last model report of
/// each machine. The job writes its own audit entry.
///
/// # Errors
/// `NotFound` for no such copy; `ChecksItself` for a speech model; `NotValidatable` for a copy that is not `downloaded` or `validated`; `NotLoaded`
/// for a copy that no server of its machine holds ready; `Jobs` or `Database` when the job cannot be written.
pub async fn validate<S: std::hash::BuildHasher>(
    conn: &mut PgConnection,
    (id, loads): (CopyId, &HashMap<(DeviceId, CopyId), Load, S>),
    asker: Asker,
    now: DateTime<Utc>,
) -> Result<(Copy, JobId), Error> {
    let copy = store::locked(conn, id).await?.ok_or(Error::NotFound)?;
    if copy.format == Format::OnnxTransducer {
        return Err(Error::ChecksItself);
    }
    let listed = super::listed(conn, copy.clone())
        .await?
        .ok_or(Error::NotFound)?;
    if !matches!(
        listed.status.state,
        CopyState::Downloaded | CopyState::Validated
    ) {
        return Err(Error::NotValidatable(listed.status.state));
    }
    let server = loads
        .get(&(copy.device, id))
        .filter(|load| matches!(load.state, LoadState::Ready | LoadState::Active))
        .ok_or(Error::NotLoaded)?
        .server;
    let release = store::runtimes(&mut *conn)
        .await?
        .into_iter()
        .find(|(device, entry)| *device == copy.device && entry.server == server)
        .map(|(_, entry)| entry.release);
    let actor = actor_of(asker.0.actor.kind());
    let probe = Probe::TextShort.as_str();
    let wanted = order::measure((id, server, probe), (copy.device, actor));
    let job = jobs::enqueue_in(conn, wanted, asker, now).await?;
    let validation = Validation {
        copy: id,
        pull_job: copy.pull_job,
        job: job.id,
        server,
        release,
        asked_at: now,
    };
    store::set_validation(conn, &validation).await?;
    Ok((copy, job.id))
}
