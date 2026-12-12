//! H89 fences the installed declaration before dispatch and accepts only a matched settlement.

use chrono::{DateTime, Utc};
use daemon_core::wire::WorkType;
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::{
    ids::DeviceId,
    work::jobs::{ConfigurationReport, Job},
};

pub(in crate::work::jobs) async fn stamp(
    conn: &mut PgConnection,
    job: &Job,
    (app, device): (Uuid, DeviceId),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO jobs.application_configuration_work (job_id, application_id, device_id, generation)
         SELECT $1, application_id, device_id, history_generation
           FROM jobs.application_machines WHERE application_id = $2 AND device_id = $3 FOR UPDATE",
    )
    .bind(job.id)
    .bind(app)
    .bind(device)
    .execute(conn)
    .await?;
    Ok(())
}

pub(in crate::work::jobs) async fn at_claim(
    conn: &mut PgConnection,
    job: &Job,
    (device, capable): (DeviceId, bool),
) -> Result<bool, sqlx::Error> {
    let Some(app) = affected(job) else {
        return Ok(false);
    };
    let eligible = capable && job.asked.work_type != WorkType::ApplicationRemove;
    let offered = sqlx::query_scalar(
        "WITH binding AS (
            SELECT application_id, device_id, history_generation FROM jobs.application_machines
             WHERE application_id = $1 AND device_id = $2 FOR UPDATE
         )
         INSERT INTO jobs.application_configuration
            (application_id, device_id, generation, work_id, attempt, offered)
         SELECT application_id, device_id, history_generation, $3, $4,
                $5 AND EXISTS (SELECT 1 FROM jobs.application_configuration_work stamp
                    WHERE stamp.job_id = $3 AND stamp.application_id = $1 AND stamp.device_id = $2
                      AND stamp.generation = binding.history_generation)
           FROM binding
         ON CONFLICT (application_id) DO UPDATE SET
            device_id = excluded.device_id, generation = excluded.generation,
            work_id = excluded.work_id, attempt = excluded.attempt, offered = excluded.offered,
            revision = NULL, recorded_at = NULL, services = NULL, confirmed_signer = NULL, evidence_until = NULL
         RETURNING offered",
    )
    .bind(app)
    .bind(device)
    .bind(job.id)
    .bind(i64::from(job.attempt))
    .bind(eligible)
    .fetch_optional(conn)
    .await?;
    Ok(offered.unwrap_or(false))
}

pub(in crate::work::jobs) async fn settle(
    conn: &mut PgConnection,
    job: &Job,
    (device, report): (DeviceId, ConfigurationReport<'_>),
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    if !matches!(
        job.asked.work_type,
        WorkType::ApplicationApply | WorkType::ApplicationBack
    ) {
        return Ok(());
    }
    let Some(app) = affected(job) else {
        return Ok(());
    };
    sqlx::query(
        "WITH binding AS (
            SELECT application_id, device_id, history_generation FROM jobs.application_machines
             WHERE application_id = $1 AND device_id = $2 AND history_installed FOR UPDATE
         )
         UPDATE jobs.application_configuration AS snapshot
            SET revision = gen_random_uuid(), recorded_at = $5, services = $6, confirmed_signer = $7, evidence_until = $8
           FROM jobs.application_configuration_work AS stamp, binding
          WHERE snapshot.application_id = $1 AND snapshot.device_id = $2 AND snapshot.work_id = $3
            AND snapshot.attempt = $4 AND snapshot.offered AND snapshot.revision IS NULL AND $8 > $5
            AND stamp.job_id = $3 AND stamp.application_id = $1 AND stamp.device_id = $2
            AND snapshot.generation = stamp.generation AND snapshot.generation = binding.history_generation",
    )
    .bind(app)
    .bind(device)
    .bind(job.id)
    .bind(i64::from(job.attempt))
    .bind(now)
    .bind(Json(&report.projection.services))
    .bind(report.confirmed_key.as_str())
    .bind(report.evidence_until)
    .execute(conn)
    .await?;
    Ok(())
}

fn affected(job: &Job) -> Option<Uuid> {
    if !matches!(
        job.asked.work_type,
        WorkType::ApplicationApply | WorkType::ApplicationBack | WorkType::ApplicationRemove
    ) {
        return None;
    }
    job.asked.parameters["application"].as_str()?.parse().ok()
}

/// Retire the proofs and grants of the exact device in the enrollment transaction.
pub(in crate::work::jobs) async fn invalidate(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<(), sqlx::Error> {
    sqlx::query_scalar::<_, Uuid>(
        "SELECT application_id FROM jobs.application_machines WHERE device_id = $1
         ORDER BY application_id FOR UPDATE",
    )
    .bind(device)
    .fetch_all(&mut *conn)
    .await?;
    sqlx::query("DELETE FROM jobs.application_configuration_grants WHERE device_id = $1")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM jobs.application_configuration WHERE device_id = $1")
        .bind(device)
        .execute(&mut *conn)
        .await?;
    sqlx::query("DELETE FROM jobs.application_configuration_work WHERE device_id = $1")
        .bind(device)
        .execute(conn)
        .await?;
    Ok(())
}

pub(in crate::work::jobs) struct Subject {
    pub token: crate::ids::TokenId,
    pub owner: crate::ids::OperatorId,
    pub app: Uuid,
    pub device: DeviceId,
    pub agent: bool,
}

#[derive(sqlx::FromRow)]
pub(in crate::work::jobs) struct ConfigurationRow {
    pub revision: Option<Uuid>,
    pub recorded_at: Option<DateTime<Utc>>,
    pub evidence_until: Option<DateTime<Utc>>,
    pub authorization_until: Option<DateTime<Utc>>,
    pub services:
        Option<Json<Vec<daemon_core::wire::application_configuration::RestartDeclaration>>>,
    pub reconciling: bool,
}

/// Match authorization and read proof in one SQL snapshot.
pub(in crate::work::jobs) async fn read(
    db: &sqlx::PgPool,
    subject: Subject,
    now: DateTime<Utc>,
) -> Result<Option<ConfigurationRow>, sqlx::Error> {
    sqlx::query_as(
        "SELECT snapshot.revision, snapshot.recorded_at, snapshot.services, snapshot.evidence_until,
                LEAST(token.expires_at, token.last_used_at + token.idle_seconds * interval '1 second',
                      parent.expires_at, parent.last_used_at + parent.idle_seconds * interval '1 second',
                      granted.expires_at) AS authorization_until,
                COALESCE(work.state IN ('claimed', 'preparing', 'running', 'finishing'), false) AS reconciling
         FROM jobs.application_machines AS binding
         JOIN devices.devices AS device ON device.id = binding.device_id AND device.metrics_source = 'daemon'
         JOIN access.operators AS owner ON owner.id = $2
         JOIN access.api_tokens AS token ON token.id = $1 AND token.operator_id = owner.id
           AND (token.expires_at IS NULL OR token.expires_at > $6)
           AND (token.idle_seconds IS NULL OR token.last_used_at + token.idle_seconds * interval '1 second' > $6)
         LEFT JOIN access.api_tokens AS parent ON NOT $5 AND token.kind = 'command_line'
           AND parent.id = token.parent_id AND parent.operator_id = owner.id
           AND parent.kind IN ('login', 'browser') AND parent.expires_at > $6
           AND (parent.idle_seconds IS NULL OR parent.last_used_at + parent.idle_seconds * interval '1 second' > $6)
         LEFT JOIN jobs.application_configuration_grants AS granted ON $5
           AND granted.credential_id = token.id AND granted.operator_id = owner.id
           AND granted.application_id = binding.application_id AND granted.device_id = binding.device_id
           AND granted.generation = binding.history_generation AND granted.expires_at > $6
         LEFT JOIN jobs.application_configuration AS snapshot ON snapshot.application_id = binding.application_id
           AND snapshot.device_id = binding.device_id AND snapshot.generation = binding.history_generation
           AND (snapshot.revision IS NULL OR snapshot.evidence_until > $6)
         LEFT JOIN jobs.jobs AS work ON work.id = snapshot.work_id
         WHERE binding.application_id = $3 AND binding.device_id = $4
           AND (NOT $5 AND (token.kind IN ('login', 'browser') OR parent.id IS NOT NULL)
             OR $5 AND token.kind = 'api_key' AND token.scope = 'write' AND token.made_for = 'agent'
               AND 'APPLICATION_CONFIGURATION' = ANY(token.permissions) AND binding.history_installed
               AND granted.credential_id IS NOT NULL)",
    )
    .bind(subject.token)
    .bind(subject.owner)
    .bind(subject.app)
    .bind(subject.device)
    .bind(subject.agent)
    .bind(now)
    .fetch_optional(db)
    .await
}
