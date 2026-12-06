//! Only the bound device, generation, and attempt can publish a lease receipt.

use chrono::{DateTime, Utc};
use daemon_core::wire::{
    DeviceReport, DeviceStage, Lease, Reported, WorkReport, WorkState, WorkType,
};
use sqlx::PgConnection;

use super::{
    attempt, authority, enqueue, lease_scope, leases, lock, parameters, retire,
    store::{self, Recorded},
};
use crate::{
    clock::Clock,
    fleet::{
        device_leases::{LeaseBook, LeaseScope, PrepareOutcome, Progress, ReclaimOutcome, Worker},
        events::{ClientAddr, Operator},
    },
    ids::JobId,
    work::jobs::{
        Error, Job, Reporting, State,
        lifecycle::{self, Refusal},
        store as job_store, trail,
    },
};

pub(crate) async fn report_in(
    conn: &mut PgConnection,
    worker: Worker,
    report: &WorkReport,
    (client, clock): (ClientAddr, &dyn Clock),
) -> Result<Reporting, Error> {
    let Some(device) = report.device.as_ref() else {
        return Ok(Reporting::Malformed);
    };
    if report.log.is_some() || report.result.is_some() || report.progress.is_some() {
        return Ok(Reporting::Malformed);
    }
    lock(conn, worker.account).await?;
    let id = JobId::from(report.id);
    let Some(recorded) = store::receipt(conn, id, worker.account).await? else {
        return Ok(Reporting::NotHolder);
    };
    let Some(job) = job_store::job_locked(conn, id).await? else {
        return Ok(Reporting::NotHolder);
    };
    let kind = job.asked.work_type;
    if !recorded.matches(device.scope(), kind)
        || job.attempt != report.attempt
        || job.last_device != Some(worker.node)
    {
        return Ok(Reporting::NotHolder);
    }
    if !device.fits(kind, report.state) || parameters(&job)?.scope() != device.scope() {
        return Ok(Reporting::Malformed);
    }
    let incoming = Recorded {
        state: report.state,
        device: device.clone(),
    };
    if job.state.is_final() {
        return Ok(replay(
            &job,
            &incoming,
            recorded.report.as_ref().map(|prior| &prior.0),
            clock.now(),
        ));
    }
    accept(conn, (worker, &job), (report, incoming), (client, clock)).await
}

async fn accept(
    conn: &mut PgConnection,
    (worker, job): (Worker, &Job),
    (report, incoming): (&WorkReport, Recorded),
    (client, clock): (ClientAddr, &dyn Clock),
) -> Result<Reporting, Error> {
    let kind = job.asked.work_type;
    let scope = lease_scope(incoming.device.scope());
    if kind == WorkType::DevicePrepare
        && !authority::prepare_is_allowed(conn, (worker.account, scope), clock).await?
    {
        let now = clock.now();
        retire(conn, job, (worker.node, client, now)).await?;
        enqueue::enqueue_if_releasing(
            conn,
            (worker.account, scope),
            ((Operator::hub(), client), now),
        )
        .await?;
        return Ok(Reporting::NotHolder);
    }
    let now = clock.now();
    let mut next = match lifecycle::device::reported(job, worker.node, report, now) {
        Ok(next) => next,
        Err(Refusal::NotHolder) => return Ok(Reporting::NotHolder),
        Err(Refusal::Malformed) => return Ok(Reporting::Malformed),
    };
    let claim = attempt(worker, job)?;
    let permission = leases::edit_in(conn, worker.account, |book| {
        apply(book, (scope, claim, kind), (&incoming.device, clock.now()))
    })
    .await?;
    let Ok(deadline) = permission else {
        return Ok(Reporting::NotHolder);
    };
    if let (Some(hard_end), Some(renewed)) = (deadline, next.lease_ends_at) {
        next.lease_ends_at = Some(renewed.min(hard_end));
    }
    store::save_report(conn, job.id, worker.account, &incoming).await?;
    job_store::save(conn, &next).await?;
    if next.state.is_final() {
        trail::attempt_ended(
            conn,
            &next,
            (worker.node, next.state.as_str()),
            (client, now),
        )
        .await?;
    }
    if kind == WorkType::DevicePrepare && matches!(incoming.device, DeviceReport::Failed { .. }) {
        super::enqueue_in(
            conn,
            (worker.account, scope),
            ((Operator::hub(), client), now),
        )
        .await?;
    }
    Ok(acknowledged(&next, now))
}

fn replay(
    job: &Job,
    incoming: &Recorded,
    prior: Option<&Recorded>,
    now: DateTime<Utc>,
) -> Reporting {
    let same = prior == Some(incoming)
        && match incoming.state {
            WorkState::Done => job.state == State::Done,
            WorkState::Failed | WorkState::Refused => job.state == State::Failed,
            WorkState::Stopped => job.state == State::Stopped,
            _ => false,
        };
    if same {
        acknowledged(job, now)
    } else {
        Reporting::NotHolder
    }
}

fn apply(
    book: &mut LeaseBook,
    (scope, claim, kind): (LeaseScope, leases::Claim, WorkType),
    (report, now): (&DeviceReport, DateTime<Utc>),
) -> Result<Option<DateTime<Utc>>, leases::Error> {
    match report {
        DeviceReport::Progress {
            stage: DeviceStage::Reclaiming,
            ..
        } => {
            book.reclaim_progress(scope, claim, now)?;
        }
        DeviceReport::Progress {
            stage,
            estimate_seconds,
            ..
        } => {
            let progress = match stage {
                DeviceStage::Downloading => Progress::Downloading,
                DeviceStage::Provisioning => Progress::Provisioning,
                DeviceStage::Booting => Progress::Booting,
                DeviceStage::Reclaiming => return Err(leases::Error::Validation),
            };
            let current =
                book.prepare_progress(scope, claim, (progress, *estimate_seconds), now)?;
            return Ok(current.ends_at);
        }
        DeviceReport::Ready { .. } => {
            book.prepare_finished(scope, claim, PrepareOutcome::Ready, now)?;
        }
        DeviceReport::Clean { .. } => {
            book.reclaim_finished(scope, claim, ReclaimOutcome::Clean, now)?;
        }
        DeviceReport::PhoneClean { receipt, .. } => {
            book.reclaim_finished(
                scope,
                claim,
                ReclaimOutcome::PhoneClean(receipt.clone()),
                now,
            )?;
        }
        DeviceReport::Failed { .. } if kind == WorkType::DevicePrepare => {
            book.prepare_finished(scope, claim, PrepareOutcome::Failed, now)?;
        }
        DeviceReport::Failed { .. } => {
            book.reclaim_finished(scope, claim, ReclaimOutcome::Failed, now)?;
        }
    }
    Ok(None)
}

fn acknowledged(job: &Job, now: DateTime<Utc>) -> Reporting {
    Reporting::Reported(Reported {
        lease: Lease {
            until: job.lease_ends_at.or(job.ended_at).unwrap_or(now),
        },
        stop: None,
        log_end: None,
    })
}
