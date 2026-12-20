//! A holder's report (K10 Section 7), and the end of leases that ran out and attempts too long.

use chrono::{DateTime, Utc};
use daemon_core::{
    device_key::KeyId,
    wire::{
        Lease, Reported, StopOrder, StopReason, WorkKind, WorkReport, WorkState, WorkType,
        application_configuration::Projection,
    },
};
use sqlx::PgConnection;

use super::{
    Error, Queue, Reporting, application_apply, catalogue_overrides, ended,
    lifecycle::{self, Refusal},
    model::{Fault, Job, State},
    placement,
    repository_source::SourceConfirmation,
    results, store, trail,
};
use crate::{
    fleet::events::{Bus, ClientAddr},
    ids::{DeviceId, JobId},
};

/// Answers the report of `device` at `now` (K10 Section 7).
///
/// # Errors
/// `Database` or `Events` when a change cannot be written; nothing is changed then.
pub async fn report(
    queue: Queue<'_>,
    device: DeviceId,
    (report, artifact_retained): (&WorkReport, bool),
    (client, now): (ClientAddr, DateTime<Utc>),
) -> Result<Reporting, Error> {
    let mut tx = queue.db.begin().await?;
    let outcome = report_in(
        &mut tx,
        queue.bus,
        (device, report, artifact_retained, ReportEvidence::default()),
        (client, now),
    )
    .await;
    ended(tx, outcome).await
}

/// Private H89 evidence verified against the original body and locked confirmed signer.
pub(crate) struct ConfigurationReport<'a> {
    pub confirmed_key: &'a KeyId,
    pub projection: &'a Projection,
    pub evidence_until: DateTime<Utc>,
}

/// Evidence from the signed transport, withdrawn before the generic report is recorded.
#[derive(Default)]
pub(crate) struct ReportEvidence<'a> {
    pub digest: Option<&'a [u8; 32]>,
    pub configuration: Option<ConfigurationReport<'a>>,
    pub source_confirmation: Option<&'a mut SourceConfirmation>,
}

/// Records the report in the caller's transaction, which can also hold daemon authentication locks.
pub(crate) async fn report_in(
    conn: &mut PgConnection,
    bus: &Bus,
    (device, report, artifact_retained, evidence): (
        DeviceId,
        &WorkReport,
        bool,
        ReportEvidence<'_>,
    ),
    (client, now): (ClientAddr, DateTime<Utc>),
) -> Result<Reporting, Error> {
    let work_off = store::machine_locked(conn, device)
        .await?
        .is_some_and(|machine| placement::is_off(&machine, now));
    let Some(job) = store::job_locked(conn, JobId::from(report.id)).await? else {
        return Ok(if work_off {
            Reporting::Off
        } else {
            Reporting::NotHolder
        });
    };
    let host = job.asked.kind == WorkKind::Host;
    if work_off && !host {
        return Ok(Reporting::Off);
    }
    let is_override = job.asked.work_type.is_catalogue_override();
    if is_override {
        if evidence.digest.is_none() {
            return Ok(Reporting::NotHolder);
        }
        if let Some(answer) =
            catalogue_overrides::replay(conn, &job, device, (report, evidence.digest)).await?
        {
            return Ok(Reporting::Reported(answer));
        }
    } else if let Some(answer) = final_replay(&job, device, report) {
        return Ok(Reporting::Reported(answer));
    }
    let next = match lifecycle::reported(&job, device, report, now) {
        Ok(next) => next,
        Err(Refusal::NotHolder) => return Ok(Reporting::NotHolder),
        Err(Refusal::Malformed) => return Ok(Reporting::Malformed),
    };
    if next.state == State::Done
        && job.asked.parameters["recipe"] == "source_image_v1"
        && (!artifact_retained || !next.result.as_ref().is_some_and(source_succeeded))
    {
        return Ok(Reporting::Malformed);
    }
    save_report(
        conn,
        bus,
        (device, &job, next, report, evidence),
        (client, now),
    )
    .await
}

async fn save_report(
    conn: &mut PgConnection,
    bus: &Bus,
    (device, job, mut next, report, evidence): (
        DeviceId,
        &Job,
        Job,
        &WorkReport,
        ReportEvidence<'_>,
    ),
    (client, now): (ClientAddr, DateTime<Utc>),
) -> Result<Reporting, Error> {
    if let Some(part) = &report.log
        && lifecycle::log_fits(job, part.from, part.text.len())
    {
        store::append_log(conn, job.id, part.from, &trail::clean_log(&part.text)).await?;
        next.log_end = job.log_end + part.text.len() as u64;
    }
    if job.asked.work_type == WorkType::CatalogueOverrideApply
        && !next.state.is_final()
        && next.stop.is_none()
        && !catalogue_overrides::still_authorized(conn, job, now).await?
    {
        next.stop = Some(StopReason::Superseded);
    }
    if job.asked.work_type.is_catalogue_override()
        && let Some(digest) = evidence.digest
        && !catalogue_overrides::record(conn, (device, job), (&mut next, report, digest), now)
            .await?
    {
        return Ok(Reporting::Malformed);
    }
    store::save(conn, &next).await?;
    if next.state == State::Done
        && matches!(
            job.asked.work_type,
            WorkType::ApplicationApply | WorkType::CatalogueOverrideApply
        )
    {
        application_apply::watch::add(conn, &next, now).await?;
    }
    if next.state == State::Done
        && let Some(configuration) = evidence.configuration
    {
        store::configuration::settle(conn, &next, (device, configuration), now).await?;
    }
    record_end(conn, bus, (device, job, &next, report.state), (client, now)).await?;
    // A cancel that came too late (K10 Section 6.4.6) does not change what the apply started.
    if next.state == State::Done
        && job.stop.is_none_or(|stop| stop == StopReason::Operator)
        && job.asked.work_type == WorkType::ApplicationApply
        && let Some(proof) = evidence.source_confirmation
    {
        proof.accept(&next);
    }
    Ok(Reporting::Reported(Reported {
        lease: Lease {
            until: next.lease_ends_at.unwrap_or(now),
        },
        stop: next.stop.map(|reason| StopOrder { reason }),
        log_end: Some(next.log_end),
    }))
}

async fn record_end(
    conn: &mut PgConnection,
    bus: &Bus,
    (device, job, next, reported): (DeviceId, &Job, &Job, WorkState),
    (client, now): (ClientAddr, DateTime<Utc>),
) -> Result<(), Error> {
    if reported == WorkState::Refused {
        if counts_toward_cooldown(job.asked.kind) {
            fault(conn, bus, (device, Fault::Refused), now).await?;
        }
        trail::attempt_ended(conn, next, (device, "refused"), (client, now)).await?;
    } else if next.state.is_final() {
        trail::attempt_ended(conn, next, (device, next.state.as_str()), (client, now)).await?;
    }
    Ok(())
}

fn counts_toward_cooldown(kind: WorkKind) -> bool {
    matches!(kind, WorkKind::Container | WorkKind::Native)
}

fn source_succeeded(result: &daemon_core::wire::WorkResult) -> bool {
    result.outcome == "succeeded"
        && result.cleanup.isolation == "deleted"
        && result.cleanup.checkout == "deleted"
}

// An owner that lost the acknowledgement may repeat its final report without replaying the work.
fn final_replay(job: &Job, device: DeviceId, report: &WorkReport) -> Option<Reported> {
    let host = job.asked.kind == WorkKind::Host;
    if (!host && job.asked.parameters["recipe"] != "source_image_v1")
        || job.last_device != Some(device)
        || job.attempt != report.attempt
        || !job.state.is_final()
        || lifecycle::reported_state(report.state, host) != Some(job.state)
        || report.log.is_some()
    {
        return None;
    }
    let sent = report.result.as_ref()?;
    let accepted = if host {
        results::for_host_job(sent, report.state, job)?
    } else {
        results::checked(sent, job.asked.kind)?
    };
    let stored = job.result.as_ref()?;
    if stored != &accepted {
        // Older Hubs accepted a volume count even when the removal kept its data.
        let mut stored = stored.clone();
        results::mask_unrequested_removal_volumes(job, &mut stored);
        if stored != accepted {
            return None;
        }
    }
    Some(Reported {
        lease: Lease {
            until: job.ended_at?,
        },
        stop: None,
        log_end: Some(job.log_end),
    })
}

/// Counts a job that the machine refused or lost; the fifth in 1 hour gives the machine no
/// work for 1 hour, with an event (K10 Section 11, SF-011).
async fn fault(
    conn: &mut PgConnection,
    bus: &Bus,
    (device, fault): (DeviceId, Fault),
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let recent =
        store::add_fault(conn, (device, fault), now, now - placement::FAULT_WINDOW).await?;
    if let Some(until) = placement::off_until(recent, now) {
        store::set_off_until(conn, device, until).await?;
        trail::set_off(conn, bus, device, now).await?;
    }
    Ok(())
}

/// Ends each lease that ran out by `now` and each attempt over its limit (K10 Section 7); returns
/// how many jobs changed.
///
/// # Errors
/// `Database` or `Events` when a change cannot be written; nothing is changed then.
pub async fn end_lost(queue: Queue<'_>, now: DateTime<Utc>) -> Result<usize, Error> {
    let mut tx = queue.db.begin().await?;
    let outcome = end_lost_in(&mut tx, queue.bus, now).await;
    ended(tx, outcome).await
}

async fn end_lost_in(
    conn: &mut PgConnection,
    bus: &Bus,
    now: DateTime<Utc>,
) -> Result<usize, Error> {
    let client = trail::HUB_ADDRESS;
    let mut changed = 0;
    for job in store::ended_leases(conn, now).await? {
        let Some(device) = job.holder else { continue };
        let next = lifecycle::lease_lost(&job, now);
        store::save(conn, &next).await?;
        if counts_toward_cooldown(job.asked.kind) {
            fault(conn, bus, (device, Fault::Lost), now).await?;
        }
        trail::attempt_ended(conn, &next, (device, "lease_ended"), (client, now)).await?;
        changed += 1;
    }
    for job in store::over_time(conn, now).await? {
        let Some(device) = job.holder else { continue };
        if !lifecycle::overdue(&job, now) {
            continue;
        }
        let (next, reason) = if job.asked.kind == WorkKind::Host {
            (lifecycle::orphan(&job, now), "orphan")
        } else {
            (lifecycle::expired(&job, now), "expired")
        };
        store::save(conn, &next).await?;
        trail::attempt_ended(conn, &next, (device, reason), (client, now)).await?;
        changed += 1;
    }
    Ok(changed + super::hosting::expire_waiting(conn, now).await?)
}
