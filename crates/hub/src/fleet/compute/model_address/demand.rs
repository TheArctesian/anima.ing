//! One idempotent step per route poll. Only the bound machine can receive work.
use super::{
    Bound,
    catalog::Error,
    route::{ModelAddressRoute as Route, is_fresh},
};
use crate::{
    fleet::{
        compute::{
            copies::{
                self, CopyState, Listed, Origin,
                loads::{Load, LoadState},
                order,
            },
            library::Format,
        },
        events::{ClientAddr, Operator},
    },
    ids::{CopyId, DeviceId},
    work::jobs::{self, Job, State},
};
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::{model_work::names::Actor, wire::WorkType};
use sqlx::PgPool;
use std::collections::HashMap;

pub(super) fn eligible(one: &Listed) -> bool {
    one.status.state == CopyState::Validated
        || (automatic(one)
            && matches!(
                one.status.state,
                CopyState::Downloaded | CopyState::Validating
            ))
}

fn automatic(one: &Listed) -> bool {
    one.copy.format == Format::Gguf && one.copy.origin == Origin::Pulled
}

pub(super) struct Demand<'a> {
    pub bound: &'a Bound,
    pub callers: &'a super::stop::Waiters,
    pub waiter: Option<uuid::Uuid>,
    pub client: ClientAddr,
    pub share: u8,
    pub refresh: bool,
    pub loads: &'a HashMap<(DeviceId, CopyId), Load>,
}

fn blocked(job: &Job, now: DateTime<Utc>) -> Option<&'static str> {
    if job.asked.work_type == WorkType::ModelKeep || job.state == State::Stopped {
        return None;
    }
    if !job.state.is_final() {
        return Some(if job.refused_by.is_empty() {
            "loading"
        } else {
            "load_failed"
        });
    }
    let reason = job.reason.as_deref();
    let retry = if reason == Some("memory_busy") { 2 } else { 15 };
    if job.state == State::Done
        || job
            .ended_at
            .is_some_and(|end| now - end >= TimeDelta::seconds(retry))
    {
        return None;
    }
    Some(match reason {
        Some("memory_share") => "does_not_fit",
        Some("memory_busy") => "memory_busy",
        _ => "load_failed",
    })
}

impl Demand<'_> {
    fn pending(&self, id: CopyId, recent: &[Job]) -> Route {
        let mut pending = Route::pending("loading", id);
        pending.step = Some(
            if recent
                .iter()
                .any(|job| job.asked.work_type == WorkType::ModelMeasure && !job.state.is_final())
            {
                "validate"
            } else {
                "report"
            },
        );
        if let Some(load) = recent
            .iter()
            .find(|j| j.asked.work_type == WorkType::ModelLoad && !j.state.is_final())
        {
            self.callers.join(load.id, self.waiter, None);
            pending.step = Some("load");
            pending.load_job = Some(async_graphql::ID(load.id.to_string()));
        }
        pending
    }

    pub async fn advance(
        &self,
        db: &PgPool,
        one: &Listed,
        now: DateTime<Utc>,
    ) -> Result<Route, Error> {
        let device = self.bound.device;
        let id = one.copy.id;
        let mut tx = db.begin().await?;
        if !self.bound.lock(&mut tx).await? {
            return Ok(Route::refused("policy_stops"));
        }
        let Some(copy) = copies::store::locked(&mut tx, id).await? else {
            return Ok(Route::refused("no_validated_copy"));
        };
        if copy.device != device || copy.pull_job != one.copy.pull_job || copy.delete_job.is_some()
        {
            return Ok(Route::refused("no_validated_copy"));
        }
        let recent = jobs::serving_jobs(&mut tx, device, id, copy.pull_job).await?;
        let mut pending = self.pending(id, &recent);
        for job in &recent {
            if let Some(code) = blocked(job, now) {
                return Ok(if code == "loading" {
                    pending
                } else {
                    Route::refused(code)
                });
            }
        }
        let last = |kind| recent.iter().find(|job| job.asked.work_type == kind);
        let report = last(WorkType::ModelReport).filter(|j| j.state == State::Done);
        let loaded = last(WorkType::ModelLoad).filter(|j| j.state == State::Done);
        let refresh = self.refresh
            || report.is_none_or(|r| {
                r.ended_at.is_none_or(|at| !is_fresh(now, at))
                    || loaded.is_some_and(|j| j.ended_at > Some(r.created_at))
            });
        let asker = (Operator::hub(), self.client);
        let load = self.loads.get(&(device, id));
        if refresh || load.is_some_and(|l| !matches!(l.state, LoadState::Ready | LoadState::Active))
        {
            jobs::enqueue_in(&mut tx, order::report((device, Actor::Hub)), asker, now).await?;
        } else if !automatic(one) {
            return Ok(Route::refused("load_failed"));
        } else if let Some(load) = load {
            if report.and_then(|r| r.ended_at) == Some(load.read_at)
                && one.status.state == CopyState::Downloaded
            {
                if last(WorkType::ModelMeasure)
                    .is_some_and(|j| j.ended_at.is_some_and(|t| now - t < TimeDelta::seconds(15)))
                {
                    return Ok(Route::refused("load_failed"));
                }
                pending.step = Some("validate");
                copies::validation::validate(&mut tx, (id, self.loads), asker, now).await?;
            }
        } else if one.status.state != CopyState::Validating {
            let job = jobs::enqueue_in(&mut tx, order::demand(device, id, self.share), asker, now)
                .await?;
            self.callers.join(job.id, self.waiter, Some(now));
            pending.step = Some("load");
            pending.load_job = Some(async_graphql::ID(job.id.to_string()));
        }
        tx.commit().await?;
        Ok(pending)
    }
}

/// Resolve only the engine family. The caller verifies it against the local inventory.
pub(super) async fn engine(
    db: &PgPool,
    device: DeviceId,
    server: uuid::Uuid,
) -> Result<&'static str, Error> {
    let worker=sqlx::query_scalar::<_,bool>(
        "SELECT EXISTS (SELECT 1 FROM compute.server_runtimes WHERE device_id=$1 AND server_id=$2 AND version LIKE 'magnitude-%')"
    ).bind(device).bind(server).fetch_one(db).await?;
    Ok(if worker { "magnitude" } else { "llama.cpp" })
}
