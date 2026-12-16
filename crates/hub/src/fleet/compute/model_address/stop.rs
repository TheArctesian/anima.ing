//! A cancellation identifies one automatic load and one of its callers. Forgetting
//! the caller set (restart, overflow or an old address) disables cancellation for
//! that job. An idle load can still expire normally.
use super::{Bound, catalog::Error};
use crate::{
    fleet::{
        compute::copies::{self, order},
        events::{ClientAddr, Operator},
    },
    ids::{CopyId, JobId},
    work::jobs::{self, Job, Target},
};
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::{
    model_work::names::Actor,
    wire::{StopReason, WorkType},
};
use sqlx::PgConnection;
use std::{
    collections::{HashMap, HashSet},
    sync::Mutex,
};
use uuid::Uuid;

struct Group {
    callers: HashSet<Uuid>,
    created: DateTime<Utc>,
}

#[derive(Default)]
pub(super) struct Waiters(Mutex<HashMap<JobId, Group>>);

impl Waiters {
    /// Only the transaction creating the job can start tracking it.
    pub fn join(&self, job: JobId, caller: Option<Uuid>, created: Option<DateTime<Utc>>) {
        let Ok(mut groups) = self.0.lock() else {
            return;
        };
        let Some(caller) = caller else {
            groups.remove(&job);
            return;
        };
        if let Some(now) = created {
            groups.retain(|_, g| now - g.created < TimeDelta::minutes(31));
            if groups.len() >= 4096 {
                return;
            }
            groups.insert(
                job,
                Group {
                    callers: HashSet::new(),
                    created: now,
                },
            );
        }
        if let Some(group) = groups.get_mut(&job) {
            group.callers.insert(caller);
            if group.callers.len() > 64 {
                groups.remove(&job);
            }
        }
    }

    fn last(&self, job: JobId, caller: Uuid) -> bool {
        let Ok(mut groups) = self.0.lock() else {
            return false;
        };
        let Some(group) = groups.get_mut(&job) else {
            return false;
        };
        if !group.callers.remove(&caller) || !group.callers.is_empty() {
            return false;
        }
        groups.remove(&job);
        true
    }
}

fn automatic(job: &Job, id: JobId) -> bool {
    job.id == id
        && job.asked.work_type == WorkType::ModelLoad
        && job.asked.target == Target::Model { actor: Actor::Hub }
        && job.asked.parameters["automaticShare"].is_u64()
        && !job.state.is_final()
        && job.stop.is_none()
}

fn pinned(recent: &[Job], copy: CopyId) -> bool {
    recent.iter().any(|job| match job.asked.work_type {
        WorkType::ModelKeep => {
            job.asked.parameters["keep"]["pinned"] == true || job.state != jobs::State::Done
        }
        WorkType::ModelReport => {
            job.result
                .as_ref()
                .and_then(|r| r.servers())
                .is_some_and(|servers| {
                    servers
                        .iter()
                        .flat_map(|server| &server.models)
                        .any(|model| model.copy == Uuid::from(copy) && model.pinned)
                })
        }
        _ => false,
    })
}

/// The caller locked the bound credential in this transaction, just as a
/// route poll does. Never stop a replacement job, a user load or a ready copy.
pub(super) async fn request(
    conn: &mut PgConnection,
    (bound, client, now): (&Bound, ClientAddr, DateTime<Utc>),
    (copy, job_id): (CopyId, JobId),
    (groups, caller): (&Waiters, Uuid),
) -> Result<(), Error> {
    let Some(row) = copies::store::locked(conn, copy).await? else {
        return Ok(());
    };
    if row.device != bound.device || row.delete_job.is_some() {
        return Ok(());
    }
    let recent = jobs::serving_jobs(conn, bound.device, copy, row.pull_job).await?;
    if !recent.iter().any(|job| automatic(job, job_id))
        || pinned(&recent, copy)
        || !groups.last(job_id, caller)
    {
        return Ok(());
    }
    let asker = (Operator::hub(), client);
    if let Some(job) = jobs::stop_in(conn, (job_id, StopReason::Operator), asker, now).await?
        && job.state.is_held()
    {
        // A held load may finish on the node before the next lease report.
        jobs::enqueue_in(
            conn,
            order::release(bound.device, copy),
            (Operator::hub(), client),
            now,
        )
        .await?;
    }
    Ok(())
}
