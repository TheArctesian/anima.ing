//! Host queue reads and admission fences on the named device.

pub(in crate::work::jobs) mod adopted;

use daemon_core::wire::{ADMISSION_QUEUE_SECONDS, Claim, WorkType};

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{PgConnection, PgPool};
use std::collections::HashSet;
use uuid::Uuid;

use super::{JobRow, SELECT_JOB};
use crate::{
    ids::{DeviceId, JobId},
    work::jobs::{Error, Job},
};

pub(in crate::work::jobs) const WAIT: TimeDelta = TimeDelta::minutes(10);

fn admission_wait() -> TimeDelta {
    TimeDelta::seconds(i64::try_from(ADMISSION_QUEUE_SECONDS).expect("small K10 interval"))
}

pub(in crate::work::jobs) async fn hosts_applications(
    conn: &mut PgConnection,
    device: DeviceId,
    since: DateTime<Utc>,
) -> sqlx::Result<bool> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM jobs.machines WHERE device_id = $1
         AND applications_on_at >= $2 AND NOT off_by_operator)",
    )
    .bind(device)
    .bind(since)
    .fetch_one(conn)
    .await
}

pub(in crate::work::jobs) async fn duplicate(
    conn: &mut PgConnection,
    device: DeviceId,
    (job, now): (&Job, DateTime<Utc>),
) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (
             SELECT 1 FROM jobs.jobs WHERE kind = 'host' AND machine_id = $1
              AND state = 'queued' AND work_type = $2 AND parameters = $3
              AND created_at > $4
         )",
    )
    .bind(device)
    .bind(job.asked.work_type.as_str())
    .bind(&job.asked.parameters)
    .bind(now - WAIT)
    .fetch_one(conn)
    .await?)
}

pub(in crate::work::jobs) async fn key_has_room(
    conn: &mut PgConnection,
    device: DeviceId,
    key: &str,
    now: DateTime<Utc>,
) -> Result<bool, Error> {
    let (recent, open): (i64, i64) = sqlx::query_as(
        "SELECT count(*) FILTER (WHERE created_at > $3),
                count(*) FILTER (WHERE state NOT IN ('done', 'failed', 'stopped'))
         FROM jobs.jobs WHERE machine_id = $1 AND host_api_key = $2
           AND (created_at > $3 OR state NOT IN ('done', 'failed', 'stopped'))",
    )
    .bind(device)
    .bind(key)
    .bind(now - TimeDelta::minutes(1))
    .fetch_one(conn)
    .await?;
    Ok(recent < 6 && open < 12)
}

pub(in crate::work::jobs) async fn next(
    conn: &mut PgConnection,
    device: DeviceId,
    (claim, allow_mutation, allow_override, now): (&Claim, bool, bool, DateTime<Utc>),
) -> Result<Option<Job>, Error> {
    let sql = format!(
        "{SELECT_JOB}queued WHERE kind = 'host' AND state = 'queued' AND machine_id = $1
         AND created_at > $2
         AND ($3 OR (work_type = 'container_action' AND parameters->>'action' = 'stop'))
         AND work_type = ANY($4)
         AND ($6 OR work_type NOT IN ('application_admission', 'catalogue_override_apply'))
         AND (work_type <> 'application_admission' OR (created_at > $5 AND EXISTS (
            SELECT 1 FROM hosting.catalogue_override_checks c
            WHERE c.job_id = queued.id AND c.device_id = queued.machine_id AND c.enqueued_until > $7
         )))
         AND (work_type <> 'catalogue_override_apply' OR EXISTS (
            SELECT 1 FROM hosting.catalogue_override_requests r
            JOIN hosting.catalogue_override_checks c ON c.request_id = r.id
            WHERE r.queued_job_id = queued.id AND r.approved_until > $7
              AND c.valid_until > $7 AND c.consumed_at IS NOT NULL
         ))
         AND (work_type NOT IN ('application_apply', 'application_back', 'application_remove', 'catalogue_override_apply') OR EXISTS (
            SELECT 1 FROM jobs.application_machines binding
              LEFT JOIN jobs.application_history_work work ON work.job_id = queued.id
            WHERE binding.device_id = queued.machine_id
              AND binding.application_id::text = queued.parameters->>'application'
              AND (queued.work_type <> 'application_back' OR (binding.history_installed AND work.kind = 'back'))
              AND ((binding.history_generation = work.generation
                    AND work.device_id = binding.device_id AND work.application_id = binding.application_id)
                   OR (queued.work_type IN ('application_apply', 'application_remove')
                       AND work.job_id IS NULL AND binding.history_legacy))
         ))
         AND (work_type NOT IN ('application_apply', 'application_back', 'application_remove', 'catalogue_override_apply') OR NOT EXISTS (
            SELECT 1 FROM jobs.jobs active WHERE active.machine_id = $1
               AND active.work_type IN ('application_apply', 'application_back', 'application_remove', 'catalogue_override_apply')
               AND active.parameters->>'application' = queued.parameters->>'application'
               AND active.state IN ('claimed', 'preparing', 'running', 'finishing')
         ))
         AND (work_type <> 'adopted_apply' OR NOT EXISTS (
            SELECT 1 FROM jobs.jobs active WHERE active.machine_id = $1
               AND active.work_type = 'adopted_apply'
               AND active.parameters->>'project' = queued.parameters->>'project'
               AND active.state IN ('claimed', 'preparing', 'running', 'finishing')
         ))
         ORDER BY (work_type = 'container_action' AND parameters->>'action' = 'stop') DESC, (host_api_key IS NOT NULL),
           created_at, id LIMIT 1 FOR UPDATE SKIP LOCKED"
    );
    let types: Vec<_> = claim.types.iter().map(|kind| kind.as_str()).collect();
    let row: Option<JobRow> = sqlx::query_as(&sql)
        .bind(device)
        .bind(now - WAIT)
        .bind(allow_mutation)
        .bind(&types)
        .bind(now - admission_wait())
        .bind(allow_override)
        .bind(now)
        .fetch_optional(conn)
        .await?;
    row.map(Job::try_from).transpose()
}

pub(in crate::work::jobs) async fn unclaimed_expired(
    conn: &mut PgConnection,
    now: DateTime<Utc>,
) -> Result<Vec<Job>, Error> {
    let sql = format!(
        "{SELECT_JOB}queued WHERE kind = 'host' AND state = 'queued'
         AND (created_at <= $1 OR (work_type = 'application_admission' AND created_at <= $2)
           OR (work_type = 'catalogue_override_apply' AND NOT EXISTS (
             SELECT 1 FROM hosting.catalogue_override_requests r
             JOIN hosting.catalogue_override_checks c ON c.request_id = r.id
             WHERE r.queued_job_id = queued.id AND r.approved_until > $3
               AND c.valid_until > $3 AND c.consumed_at IS NOT NULL
           )))
         ORDER BY created_at, id LIMIT 50 FOR UPDATE SKIP LOCKED"
    );
    let rows: Vec<JobRow> = sqlx::query_as(&sql)
        .bind(now - WAIT)
        .bind(now - admission_wait())
        .bind(now)
        .fetch_all(conn)
        .await?;
    rows.into_iter().map(Job::try_from).collect()
}

pub(in crate::work::jobs) async fn request(
    db: &PgPool,
    id: JobId,
    kind: WorkType,
) -> Result<Option<Job>, Error> {
    let sql = format!("{SELECT_JOB}WHERE id = $1 AND kind = 'host' AND work_type = $2");
    let row: Option<JobRow> = sqlx::query_as(&sql)
        .bind(id)
        .bind(kind.as_str())
        .fetch_optional(db)
        .await?;
    row.map(Job::try_from).transpose()
}

/// The applies of one device that run, or that ended after `since` (HSE-025), the newest first.
pub(in crate::work::jobs) async fn applies_of(
    db: &PgPool,
    device: DeviceId,
    since: DateTime<Utc>,
) -> Result<Vec<Job>, Error> {
    let sql = format!(
        "{SELECT_JOB}WHERE kind = 'host' AND work_type = 'application_apply' AND machine_id = $1
           AND (ended_at IS NULL OR ended_at >= $2)
         ORDER BY created_at DESC, id DESC LIMIT 50"
    );
    let rows: Vec<JobRow> = sqlx::query_as(&sql)
        .bind(device)
        .bind(since)
        .fetch_all(db)
        .await?;
    rows.into_iter().map(Job::try_from).collect()
}

pub(in crate::work::jobs) async fn installed_applications(
    db: &PgPool,
    device: DeviceId,
    candidates: &[Uuid],
) -> Result<HashSet<Uuid>, Error> {
    let applications: Vec<Uuid> = sqlx::query_scalar(
        "SELECT app.application_id FROM jobs.application_machines app
         WHERE app.device_id = $1 AND app.application_id = ANY($2)
           AND (app.history_installed OR (app.history_legacy AND EXISTS (
               SELECT 1 FROM jobs.jobs applied WHERE applied.machine_id = app.device_id
                 AND applied.kind = 'host' AND applied.work_type = 'application_apply'
                 AND applied.state = 'done'
                 AND applied.parameters->>'application' = app.application_id::text
           )))",
    )
    .bind(device)
    .bind(candidates)
    .fetch_all(db)
    .await?;
    Ok(applications.into_iter().collect())
}

pub(in crate::work::jobs) async fn apply_targets(
    db: &PgPool,
    fresh: DateTime<Utc>,
) -> Result<Vec<(DeviceId, String)>, Error> {
    Ok(sqlx::query_as(
        "SELECT device.id, device.name FROM jobs.machines machine
         JOIN devices.devices device ON device.id = machine.device_id
         WHERE machine.applications_on_at >= $1 AND 'application_apply' = ANY(machine.types)
           AND NOT machine.off_by_operator
         ORDER BY device.name, device.id",
    )
    .bind(fresh)
    .fetch_all(db)
    .await?)
}

pub(in crate::work::jobs) async fn available(
    db: &PgPool,
    device: DeviceId,
    fresh: DateTime<Utc>,
) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM jobs.machines
         WHERE device_id = $1 AND last_claim_at >= $2 AND 'container_action' = ANY(types))",
    )
    .bind(device)
    .bind(fresh)
    .fetch_one(db)
    .await?)
}
