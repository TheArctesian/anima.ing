//! Exact repository provenance from a digest-checked managed Apply.

use chrono::{DateTime, Utc};
use daemon_core::wire::WorkType;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    clock::Clock,
    ids::{DeviceId, JobId, RepositoryId},
};

use super::Job;

pub(crate) const ENABLED: bool = cfg!(any(test, feature = "test-support"));

pub(in crate::work) struct RepositoryApply<'a> {
    pub(in crate::work) repository: RepositoryId,
    pub(in crate::work) path: &'a str,
    pub(in crate::work) commit: &'a str,
}

pub(crate) struct SourceConfirmation {
    expiry: DateTime<Utc>,
    accepted: Option<(JobId, u32)>,
}

impl SourceConfirmation {
    pub(crate) fn new(expiry: DateTime<Utc>) -> Self {
        Self {
            expiry,
            accepted: None,
        }
    }

    pub(super) fn accept(&mut self, job: &Job) {
        self.accepted = Some((job.id, job.attempt));
    }
}

#[derive(sqlx::FromRow)]
pub(in crate::work) struct AppliedRepositorySource {
    pub(in crate::work) commit_sha: String,
    pub(in crate::work) settled_at: DateTime<Utc>,
}

pub(super) async fn stamp(
    conn: &mut PgConnection,
    job: JobId,
    device: DeviceId,
    source: RepositoryApply<'_>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO jobs.application_repository_work (job_id, device_id, repository_id, path, commit_sha)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(job)
    .bind(device)
    .bind(source.repository)
    .bind(source.path)
    .bind(source.commit)
    .execute(conn)
    .await?;
    Ok(())
}

pub(super) async fn claimed(
    conn: &mut PgConnection,
    job: &Job,
    device: DeviceId,
) -> Result<(), sqlx::Error> {
    if !ENABLED
        || !matches!(
            job.asked.work_type,
            WorkType::ApplicationApply
                | WorkType::ApplicationBack
                | WorkType::ApplicationRemove
                | WorkType::CatalogueOverrideApply
        )
    {
        return Ok(());
    }
    let Some(app) = job.asked.parameters["application"]
        .as_str()
        .and_then(|value| value.parse::<Uuid>().ok())
    else {
        return Ok(());
    };
    let generation: Option<Uuid> = sqlx::query_scalar(
        "SELECT history_generation FROM jobs.application_machines
         WHERE application_id = $1 AND device_id = $2 FOR UPDATE",
    )
    .bind(app)
    .bind(device)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(generation) = generation else {
        return Ok(());
    };
    sqlx::query("DELETE FROM jobs.application_repository_source WHERE application_id = $1 AND device_id = $2")
        .bind(app).bind(device).execute(&mut *conn).await?;
    // H89 writers retire these stamps on replacement even if they predate
    // source evidence. A surviving H87 input alone cannot cross enrollment.
    if job.asked.work_type == WorkType::ApplicationApply {
        sqlx::query(
            "INSERT INTO jobs.application_repository_source
                (application_id, device_id, generation, job_id, attempt, repository_id, path, commit_sha)
             SELECT $1, $2, $3, work.job_id, $5, work.repository_id, work.path, work.commit_sha
             FROM jobs.application_repository_work AS work
             JOIN jobs.application_history_work AS stamp USING (job_id)
             JOIN jobs.application_configuration_work AS enrolled
               ON enrolled.job_id = work.job_id AND enrolled.application_id = $1
              AND enrolled.device_id = $2 AND enrolled.generation = $3
             WHERE work.job_id = $4 AND work.device_id = $2 AND stamp.application_id = $1
               AND stamp.device_id = $2 AND stamp.generation = $3",
        )
        .bind(app).bind(device).bind(generation).bind(job.id).bind(i64::from(job.attempt))
        .execute(conn).await?;
    }
    Ok(())
}

pub(crate) async fn settle(
    conn: &mut PgConnection,
    device: DeviceId,
    proof: SourceConfirmation,
    clock: &dyn Clock,
) -> Result<(), sqlx::Error> {
    let Some((job, attempt)) = proof.accepted else {
        return Ok(());
    };
    let now = clock.now();
    if now >= proof.expiry {
        return Ok(());
    }
    // The configuration claim advances even if the worker did not negotiate
    // a settings report. No configuration fields or permission are required.
    let saved = sqlx::query(
        "UPDATE jobs.application_repository_source AS source SET settled_at = $4
         FROM jobs.application_machines AS binding
         JOIN jobs.application_configuration AS claim USING (application_id, device_id)
         JOIN jobs.application_configuration_work AS enrolled USING (application_id, device_id, generation)
         WHERE claim.work_id = source.job_id AND claim.attempt = source.attempt
           AND claim.generation = source.generation AND enrolled.job_id = source.job_id
           AND source.job_id = $1 AND source.device_id = $2 AND source.attempt = $3
           AND source.settled_at IS NULL AND binding.application_id = source.application_id
           AND binding.device_id = source.device_id AND binding.history_installed
           AND binding.history_generation = source.generation",
    )
    .bind(job)
    .bind(device)
    .bind(i64::from(attempt))
    .bind(now)
    .execute(&mut *conn)
    .await?;
    if saved.rows_affected() == 1 && clock.now() >= proof.expiry {
        sqlx::query(
            "UPDATE jobs.application_repository_source SET settled_at = NULL
                     WHERE job_id = $1 AND device_id = $2 AND attempt = $3",
        )
        .bind(job)
        .bind(device)
        .bind(i64::from(attempt))
        .execute(conn)
        .await?;
    }
    Ok(())
}

pub(super) async fn invalidate(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<(), sqlx::Error> {
    if ENABLED {
        sqlx::query("DELETE FROM jobs.application_repository_source WHERE device_id = $1")
            .bind(device)
            .execute(&mut *conn)
            .await?;
        sqlx::query("DELETE FROM jobs.application_repository_work WHERE device_id = $1")
            .bind(device)
            .execute(conn)
            .await?;
    }
    Ok(())
}

pub(in crate::work) async fn read(
    conn: &mut PgConnection,
    (app, device): (Uuid, DeviceId),
    (repository, path): (RepositoryId, &str),
) -> Result<Option<AppliedRepositorySource>, sqlx::Error> {
    sqlx::query_as(
        "SELECT source.commit_sha, source.settled_at
         FROM jobs.application_repository_source AS source
         JOIN jobs.application_machines AS binding USING (application_id, device_id)
         JOIN jobs.application_configuration AS claim
           ON claim.application_id = source.application_id AND claim.device_id = source.device_id
          AND claim.generation = source.generation AND claim.work_id = source.job_id
          AND claim.attempt = source.attempt
         WHERE source.application_id = $1 AND source.device_id = $2 AND source.repository_id = $3
           AND source.path = $4 AND source.settled_at IS NOT NULL
           AND binding.history_installed AND binding.history_generation = source.generation",
    )
    .bind(app)
    .bind(device)
    .bind(repository)
    .bind(path)
    .fetch_optional(conn)
    .await
}
