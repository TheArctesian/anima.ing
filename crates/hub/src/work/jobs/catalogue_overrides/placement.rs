use ::catalogue::overrides::is_current as current_recipe;
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{
    ADMISSION_QUEUE_SECONDS, ApplicationAdmission, CatalogueOverrideApply, Claim,
    OFFER_AGE_SECONDS, Switch, WorkKind, WorkOs, WorkType,
};
use sqlx::PgConnection;

use crate::{
    ids::DeviceId,
    work::jobs::{Error, Job},
};

pub(in crate::work::jobs) fn capability(claim: &Claim) -> bool {
    claim.os == WorkOs::Linux
        && claim.applications == Switch::On
        && claim.kinds.contains(&WorkKind::Host)
        && claim.types.contains(&WorkType::ApplicationAdmission)
        && claim.types.contains(&WorkType::CatalogueOverrideApply)
}

pub(in crate::work) async fn recent_offer(
    conn: &mut PgConnection,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "select exists (
             select 1 from jobs.machines
             where device_id = $1 and os = 'linux' and 'host' = any(kinds)
               and last_claim_at >= $2 and last_claim_at <= $3
               and types @> array['application_admission', 'catalogue_override_apply']::text[]
               and not off_by_operator and not unclean
         )",
    )
    .bind(device)
    .bind(now - TimeDelta::seconds(OFFER_AGE_SECONDS))
    .bind(now)
    .fetch_one(conn)
    .await?)
}

pub(in crate::work::jobs) async fn fit_claim(
    conn: &mut PgConnection,
    job: &Job,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    if job.asked.work_type == WorkType::ApplicationAdmission {
        return probe_is_current(conn, job, now).await;
    }
    let parameters = parameters(job)?;
    Ok(current(conn, job, &parameters, now).await?.is_some())
}

async fn probe_is_current(
    conn: &mut PgConnection,
    job: &Job,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let expires = job.created_at
        + TimeDelta::seconds(
            i64::try_from(ADMISSION_QUEUE_SECONDS).map_err(|_| Error::Unreadable)?,
        );
    if now >= expires {
        return Ok(false);
    }
    let parameters: ApplicationAdmission =
        serde_json::from_value(job.asked.parameters.clone()).map_err(|_| Error::Unreadable)?;
    let row: Option<(String, String)> = sqlx::query_as(
        "select r.intent->>'entryId', r.intent->>'recipeRevision'
         from hosting.catalogue_override_requests r
         join hosting.catalogue_override_checks c on c.request_id = r.id
         join access.api_tokens t on t.id = r.requester_id and t.operator_id = r.operator_id
         join devices.devices d on d.id = r.device_id
         where c.job_id = $1 and r.id = $2 and r.revision = $3 and r.application_id = $4
           and r.device_id = $5 and r.queued_job_id is null and r.expires_at > $6
           and c.enqueued_until > $6
           and r.intent->>'digest' = $7 and d.updated_at = (r.intent->>'deviceRevision')::timestamptz
           and t.scope = 'write' and (t.expires_at is null or t.expires_at > $6)
           and (t.idle_seconds is null or t.last_used_at + t.idle_seconds * interval '1 second' > $6)
           and ((t.kind = 'api_key' and 'CATALOGUE_OVERRIDE_REQUEST' = any(t.permissions))
                or t.kind in ('login', 'command_line', 'browser'))
         for share of t, r, c skip locked",
    )
    .bind(job.id)
    .bind(parameters.request_id)
    .bind(parameters.request_revision)
    .bind(parameters.application)
    .bind(job.asked.machine)
    .bind(now)
    .bind(&parameters.plan_digest)
    .fetch_optional(conn)
    .await?;
    Ok(
        parameters.sound()
            && row.is_some_and(|(entry, revision)| current_recipe(&entry, &revision)),
    )
}

/// The caller may hold the device or job row. Skip a conflicting review/revocation
/// lock and refuse handoff for this turn instead of inverting its lock order.
pub(in crate::work::jobs) async fn current(
    conn: &mut PgConnection,
    job: &Job,
    parameters: &CatalogueOverrideApply,
    now: DateTime<Utc>,
) -> Result<Option<DateTime<Utc>>, Error> {
    let row: Option<(DateTime<Utc>, String, String)> = sqlx::query_as(
        "select least(c.valid_until, r.approved_until, t.expires_at,
                      t.last_used_at + t.idle_seconds * interval '1 second'),
                r.intent->>'entryId', r.intent->>'recipeRevision'
         from hosting.catalogue_override_requests r
         join hosting.catalogue_override_checks c on c.request_id = r.id
         join access.api_tokens t on t.id = r.requester_id and t.operator_id = r.operator_id
         join devices.devices d on d.id = r.device_id
         join jobs.application_history_work work on work.job_id = r.queued_job_id
           and work.application_id = r.application_id and work.device_id = r.device_id
         join jobs.application_machines binding on binding.application_id = work.application_id
           and binding.device_id = work.device_id and binding.history_generation = work.generation
         where r.queued_job_id = $1 and r.id = $2 and r.revision = $3 and r.application_id = $4
           and r.device_id = $5 and r.approved_until > $6 and c.valid_until > $6
           and r.intent->>'digest' = $7 and d.updated_at = (r.intent->>'deviceRevision')::timestamptz
           and c.admission_id = $8 and c.attempt = 1 and c.consumed_at is not null
           and t.scope = 'write' and (t.expires_at is null or t.expires_at > $6)
           and (t.idle_seconds is null or t.last_used_at + t.idle_seconds * interval '1 second' > $6)
           and ((t.kind = 'api_key' and 'CATALOGUE_OVERRIDE_REQUEST' = any(t.permissions))
                or t.kind in ('login', 'command_line', 'browser'))
         for share of t, r, c, binding skip locked",
    )
    .bind(job.id)
    .bind(parameters.request_id)
    .bind(parameters.request_revision)
    .bind(parameters.application)
    .bind(job.asked.machine)
    .bind(now)
    .bind(&parameters.plan_digest)
    .bind(parameters.admission_id)
    .fetch_optional(conn)
    .await?;
    Ok(row
        .filter(|(_, entry, revision)| parameters.sound() && current_recipe(entry, revision))
        .map(|(deadline, _, _)| deadline))
}

pub(in crate::work::jobs) async fn locks_file(
    conn: &mut PgConnection,
    job: &Job,
    now: DateTime<Utc>,
) -> Result<Option<(uuid::Uuid, DateTime<Utc>)>, Error> {
    let parameters = parameters(job)?;
    Ok(current(conn, job, &parameters, now)
        .await?
        .map(|deadline| (parameters.application, deadline)))
}

fn parameters(job: &Job) -> Result<CatalogueOverrideApply, Error> {
    serde_json::from_value(job.asked.parameters.clone()).map_err(|_| Error::Unreadable)
}

/// After the exact start window, a worker keeps its ordinary lease unless the
/// requester or the installed recipe is withdrawn. Do not undo final outcomes.
pub(in crate::work::jobs) async fn still_authorized(
    conn: &mut PgConnection,
    job: &Job,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let parameters = parameters(job)?;
    let row: Option<(String, String)> = sqlx::query_as(
        "select r.intent->>'entryId', r.intent->>'recipeRevision'
         from hosting.catalogue_override_requests r
         join access.api_tokens t on t.id = r.requester_id and t.operator_id = r.operator_id
         join jobs.application_history_work work on work.job_id = r.queued_job_id
           and work.application_id = r.application_id and work.device_id = r.device_id
         join jobs.application_machines binding on binding.application_id = work.application_id
           and binding.device_id = work.device_id and binding.history_generation = work.generation
         where r.queued_job_id = $1 and r.id = $2 and r.revision = $3 and r.application_id = $4
           and r.device_id = $5 and r.intent->>'digest' = $6
           and t.scope = 'write' and (t.expires_at is null or t.expires_at > $7)
           and (t.idle_seconds is null or t.last_used_at + t.idle_seconds * interval '1 second' > $7)
           and ((t.kind = 'api_key' and 'CATALOGUE_OVERRIDE_REQUEST' = any(t.permissions))
                or t.kind in ('login', 'command_line', 'browser'))",
    )
    .bind(job.id)
    .bind(parameters.request_id)
    .bind(parameters.request_revision)
    .bind(parameters.application)
    .bind(job.asked.machine)
    .bind(&parameters.plan_digest)
    .bind(now)
    .fetch_optional(conn)
    .await?;
    Ok(row.is_some_and(|(entry, revision)| current_recipe(&entry, &revision)))
}
