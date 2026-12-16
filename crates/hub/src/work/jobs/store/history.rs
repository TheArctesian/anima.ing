//! The work of one application, newest first (HOST-036; R-691): its applies, optional rollbacks and
//! removals, each with the person who queued it, from the audit entry of the queue (LOG-006).

pub(in crate::work::jobs) mod binding;
pub(in crate::work::jobs) mod summary;

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::{
    ids::{DeviceId, JobId},
    work::jobs::{Error, Job},
};

/// The last done apply or removal of the same application before the job is an apply: the job
/// changes an installed application.
const PRIOR_IS_APPLY: &str = "(SELECT prior.work_type FROM jobs.jobs prior
      WHERE prior.machine_id = job.machine_id AND prior.kind = 'host'
        AND prior.work_type IN ('application_apply', 'application_remove')
        AND prior.state = 'done'
        AND prior.parameters->>'application' = job.parameters->>'application'
        AND (prior.created_at, prior.id) < (job.created_at, job.id)
      ORDER BY prior.created_at DESC, prior.id DESC LIMIT 1) IS NOT DISTINCT FROM 'application_apply'";

/// One item of the work of an application, as the store keeps it.
#[derive(Debug, sqlx::FromRow)]
pub(in crate::work::jobs) struct WorkRow {
    pub id: JobId,
    pub work_type: String,
    pub update: bool,
    pub state: String,
    pub reason: Option<String>,
    pub created_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    /// `None` when the audit entry of the queue is gone (after 1 year, LOG-006).
    pub actor_name: Option<String>,
}

/// At most `limit` items of `application` older than `after`, newest first.
///
/// # Errors
/// `Database`.
pub(in crate::work::jobs) async fn work(
    conn: &mut PgConnection,
    application: Uuid,
    include_back: bool,
    (limit, after): (i64, Option<(DateTime<Utc>, JobId)>),
) -> Result<Vec<WorkRow>, Error> {
    let sql = format!(
        "SELECT job.id, job.work_type, {PRIOR_IS_APPLY} AS update, job.state, job.reason,
                job.created_at, job.ended_at, queued.operator_name AS actor_name
         FROM jobs.jobs job
         LEFT JOIN LATERAL (
             SELECT entry.operator_name FROM events.audit_log entry
             WHERE entry.target_type = 'job' AND entry.target_id = job.id::text
               AND entry.action = 'create'
               AND entry.at BETWEEN job.created_at - interval '1 minute'
                                AND job.created_at + interval '1 minute'
             ORDER BY entry.at LIMIT 1
         ) queued ON true
         WHERE job.kind = 'host'
           AND (job.work_type IN ('application_apply', 'application_remove')
                OR ($5 AND job.work_type = 'application_back'))
           AND job.parameters->>'application' = $1::text
           AND ($2::timestamptz IS NULL OR (job.created_at, job.id) < ($2, $3))
         ORDER BY job.created_at DESC, job.id DESC
         LIMIT $4"
    );
    let (at, id) = after.unzip();
    Ok(sqlx::query_as(&sql)
        .bind(application)
        .bind(at)
        .bind(id)
        .bind(limit)
        .bind(include_back)
        .fetch_all(conn)
        .await?)
}

/// Whether `job` updates an application that was installed when it was queued.
///
/// # Errors
/// `Database`.
pub(in crate::work::jobs) async fn applied_before(
    conn: &mut PgConnection,
    job: &Job,
) -> Result<bool, Error> {
    let sql = format!("SELECT {PRIOR_IS_APPLY} FROM jobs.jobs job WHERE job.id = $1");
    Ok(sqlx::query_scalar(&sql)
        .bind(job.id)
        .fetch_optional(conn)
        .await?
        .unwrap_or(false))
}

/// The name of the machine as the operator sees it, or its ID when the device is gone.
///
/// # Errors
/// `Database`.
pub(in crate::work::jobs) async fn machine_name(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<String, Error> {
    let name: Option<String> = sqlx::query_scalar("SELECT name FROM devices.devices WHERE id = $1")
        .bind(device)
        .fetch_optional(conn)
        .await?;
    Ok(name.unwrap_or_else(|| device.to_string()))
}

/// A2t disposable read. A name, job receipt or past grant cannot identify an installation.
#[cfg(test)]
pub(crate) async fn staging_installation(
    conn: &mut PgConnection,
    application: Uuid,
    device: DeviceId,
    generation: Uuid,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS(SELECT FROM jobs.application_machines
         WHERE application_id=$1 AND device_id=$2 AND history_generation=$3
           AND history_known AND history_installed AND NOT history_legacy
           AND NOT EXISTS (
             SELECT FROM jobs.jobs j WHERE j.machine_id=$2
               AND j.parameters->>'application'=$1::uuid::text
               AND j.work_type IN ('application_apply','application_back',
                                   'application_remove','catalogue_override_apply')
               AND j.state IN ('queued','claimed','preparing','running','finishing')) )",
    )
    .bind(application)
    .bind(device)
    .bind(generation)
    .fetch_one(conn)
    .await
}
