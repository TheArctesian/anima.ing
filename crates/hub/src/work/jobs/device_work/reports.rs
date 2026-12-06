//! Only the bound device, generation, and attempt can publish a lease receipt.

use chrono::{DateTime, Utc};
use daemon_core::wire::{
    DeviceReport, DeviceStage, Lease, Reported, WorkReport, WorkState, WorkType,
};
use sqlx::PgConnection;

use super::{attempt, lease_scope, leases, lock, parameters};
use crate::{
    fleet::{
        device_leases::{LeaseBook, LeaseScope, PrepareOutcome, Progress, ReclaimOutcome, Worker},
        events::{ClientAddr, Operator},
    },
    ids::JobId,
    work::jobs::{
        Error, Job, Reporting, State,
        lifecycle::{self, Refusal},
        store::{self, device_work::Recorded},
        trail,
    },
};

pub(in crate::work::jobs) async fn report_in(
    conn: &mut PgConnection,
    worker: Worker,
    report: &WorkReport,
    (client, now): (ClientAddr, DateTime<Utc>),
) -> Result<Reporting, Error> {
    let Some(device) = report.device else {
        return Ok(Reporting::Malformed);
    };
    if report.log.is_some() || report.result.is_some() || report.progress.is_some() {
        return Ok(Reporting::Malformed);
    }
    lock(conn, worker.account).await?;
    let id = JobId::from(report.id);
    let Some(recorded) = store::device_work::receipt(conn, id, worker.account).await? else {
        return Ok(Reporting::NotHolder);
    };
    let Some(job) = store::job_locked(conn, id).await? else {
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
        device,
    };
    if job.state.is_final() {
        let same = recorded.report.is_some_and(|prior| prior.0 == incoming)
            && match report.state {
                WorkState::Done => job.state == State::Done,
                WorkState::Failed | WorkState::Refused => job.state == State::Failed,
                WorkState::Stopped => job.state == State::Stopped,
                _ => false,
            };
        return Ok(if same {
            acknowledged(&job, now)
        } else {
            Reporting::NotHolder
        });
    }
    let next = match lifecycle::device::reported(&job, worker.node, report, now) {
        Ok(next) => next,
        Err(Refusal::NotHolder) => return Ok(Reporting::NotHolder),
        Err(Refusal::Malformed) => return Ok(Reporting::Malformed),
    };
    let scope = lease_scope(device.scope());
    let claim = attempt(worker, &job)?;
    let accepted = leases::store::edit_in(conn, worker.account, |book| {
        apply(book, (scope, claim, kind), (device, now))
    })
    .await?;
    if accepted.is_err() {
        return Ok(Reporting::NotHolder);
    }
    store::device_work::save_report(conn, id, worker.account, incoming).await?;
    store::save(conn, &next).await?;
    if next.state.is_final() {
        trail::attempt_ended(
            conn,
            &next,
            (worker.node, next.state.as_str()),
            (client, now),
        )
        .await?;
    }
    if kind == WorkType::DevicePrepare && matches!(device, DeviceReport::Failed { .. }) {
        super::enqueue_in(
            conn,
            (worker.account, scope),
            ((Operator::hub(), client), now),
        )
        .await?;
    }
    Ok(acknowledged(&next, now))
}

fn apply(
    book: &mut LeaseBook,
    (scope, claim, kind): (LeaseScope, leases::Claim, WorkType),
    (report, now): (DeviceReport, DateTime<Utc>),
) -> Result<(), leases::Error> {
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
            book.prepare_progress(scope, claim, (progress, estimate_seconds), now)?;
        }
        DeviceReport::Ready { .. } => {
            book.prepare_finished(scope, claim, PrepareOutcome::Ready, now)?;
        }
        DeviceReport::Clean { .. } => {
            book.reclaim_finished(scope, claim, ReclaimOutcome::Clean, now)?;
        }
        DeviceReport::Failed { .. } if kind == WorkType::DevicePrepare => {
            book.prepare_finished(scope, claim, PrepareOutcome::Failed, now)?;
        }
        DeviceReport::Failed { .. } => {
            book.reclaim_finished(scope, claim, ReclaimOutcome::Failed, now)?;
        }
    }
    Ok(())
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
