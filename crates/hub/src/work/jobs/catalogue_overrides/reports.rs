use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{
    ADMISSION_HUB_SECONDS, ApplicationAdmission, Lease, Reported, WorkReport, WorkState, WorkType,
};
use sqlx::PgConnection;

use crate::{
    ids::DeviceId,
    work::jobs::{Error, Job},
};

pub(in crate::work::jobs) async fn replay(
    conn: &mut PgConnection,
    job: &Job,
    device: DeviceId,
    (report, digest): (&WorkReport, Option<&[u8; 32]>),
) -> Result<Option<Reported>, Error> {
    let Some(digest) = digest.filter(|_| job.state.is_final() && report.attempt == job.attempt)
    else {
        return Ok(None);
    };
    let acknowledged: Option<DateTime<Utc>> = sqlx::query_scalar(
        "select acknowledged_at from hosting.catalogue_override_reports
         where job_id = $1 and device_id = $2 and attempt = $3 and body_digest = $4
           and (not $5 or exists (
             select 1 from hosting.catalogue_override_checks c
             where c.job_id = $1 and c.device_id = $2
               and not exists (
                 select 1 from hosting.catalogue_override_checks newer
                 where newer.request_id = c.request_id and newer.sequence > c.sequence
               )
           ))",
    )
    .bind(job.id)
    .bind(device)
    .bind(i32::try_from(job.attempt).map_err(|_| Error::Unreadable)?)
    .bind(&digest[..])
    .bind(job.asked.work_type == WorkType::ApplicationAdmission)
    .fetch_optional(conn)
    .await?;
    Ok(acknowledged.map(|at| Reported {
        lease: Lease { until: at },
        stop: None,
        log_end: Some(job.log_end),
    }))
}

/// Persist the acknowledgement and any admission proof separately from the generic job result.
/// The signed work route reached this method with its current credential and exact raw body hash.
pub(in crate::work::jobs) async fn record(
    conn: &mut PgConnection,
    (device, job): (DeviceId, &Job),
    (next, report, digest): (&mut Job, &WorkReport, &[u8; 32]),
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    if !report.state.is_final() {
        return Ok(true);
    }
    if job.asked.work_type == WorkType::ApplicationAdmission
        && report.state == WorkState::Done
        && !admit(conn, (device, job), next, now).await?
    {
        return Ok(false);
    }
    sqlx::query(
        "insert into hosting.catalogue_override_reports (job_id, device_id, attempt, body_digest, acknowledged_at)
         values ($1, $2, $3, $4, $5)",
    )
    .bind(job.id)
    .bind(device)
    .bind(i32::try_from(job.attempt).map_err(|_| Error::Unreadable)?)
    .bind(&digest[..])
    .bind(now)
    .execute(conn)
    .await?;
    Ok(true)
}

async fn admit(
    conn: &mut PgConnection,
    (device, job): (DeviceId, &Job),
    next: &mut Job,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let Some(proof) = next
        .result
        .as_mut()
        .and_then(|result| result.admission.take())
    else {
        return Ok(false);
    };
    let input: ApplicationAdmission =
        serde_json::from_value(job.asked.parameters.clone()).map_err(|_| Error::Unreadable)?;
    let Some(claimed) = job.claimed_at else {
        return Ok(false);
    };
    if !proof.matches(&input) || !input.sound() {
        return Ok(false);
    }
    let changed = sqlx::query(
        "update hosting.catalogue_override_checks c
         set admission_id = $1, attempt = $2, accepted_at = $3,
             valid_until = least($4, r.expires_at, c.enqueued_until, t.expires_at,
                 t.last_used_at + t.idle_seconds * interval '1 second')
         from hosting.catalogue_override_requests r, access.api_tokens t
         where c.job_id = $5 and c.device_id = $6 and c.admission_id is null
           and c.request_id = $7 and r.id = c.request_id and r.revision = $8
           and r.application_id = $9 and r.device_id = $6 and r.queued_job_id is null
           and r.intent->>'digest' = $10 and r.expires_at > $3 and $4 > $3
           and c.enqueued_until > $3 and t.id = r.requester_id and t.operator_id = r.operator_id
           and t.scope = 'write' and (t.expires_at is null or t.expires_at > $3)
           and (t.idle_seconds is null or t.last_used_at + t.idle_seconds * interval '1 second' > $3)
           and ((t.kind = 'api_key' and 'CATALOGUE_OVERRIDE_REQUEST' = any(t.permissions))
                or t.kind in ('login', 'command_line', 'browser'))",
    )
    .bind(proof.admission_id)
    .bind(i32::try_from(job.attempt).map_err(|_| Error::Unreadable)?)
    .bind(now)
    .bind(claimed + TimeDelta::seconds(ADMISSION_HUB_SECONDS))
    .bind(job.id)
    .bind(device)
    .bind(input.request_id)
    .bind(input.request_revision)
    .bind(input.application)
    .bind(&input.plan_digest)
    .execute(&mut *conn)
    .await?;
    Ok(changed.rows_affected() == 1)
}
