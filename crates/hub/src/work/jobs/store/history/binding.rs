//! Stamp managed work against an installation lifetime before its queue transaction commits.

use daemon_core::wire::WorkType;
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ids::DeviceId;
use crate::work::jobs::{Error, Job};

/// Capture the installation before admission waits for the device. The device lock must come first.
pub(in crate::work::jobs) async fn rollback_target(
    conn: &mut PgConnection,
    application: Uuid,
) -> Result<(DeviceId, Uuid), Error> {
    sqlx::query_as(
        "SELECT device_id, history_generation FROM jobs.application_machines WHERE application_id = $1",
    )
    .bind(application)
    .fetch_optional(conn)
    .await?
    .ok_or(Error::Invalid("Anima did not install this application"))
}

/// The same application ID can return to the same machine while admission waits for its lock.
pub(in crate::work::jobs) async fn lock_rollback_target(
    conn: &mut PgConnection,
    application: Uuid,
    device: DeviceId,
    generation: Uuid,
) -> Result<(), Error> {
    sqlx::query_scalar::<_, Uuid>(
        "SELECT application_id FROM jobs.application_machines
         WHERE application_id = $1 AND device_id = $2 AND history_generation = $3 FOR UPDATE",
    )
    .bind(application)
    .bind(device)
    .bind(generation)
    .fetch_optional(conn)
    .await?
    .ok_or(Error::Invalid("the application binding changed"))?;
    Ok(())
}

/// Allocate the next ordinal under the binding row lock and record its exact generation.
pub(in crate::work::jobs) async fn stamp(
    conn: &mut PgConnection,
    job: &Job,
    (application, device): (Uuid, DeviceId),
) -> Result<(), Error> {
    let removal = job.asked.work_type == WorkType::ApplicationRemove;
    let saved = sqlx::query(
        "WITH binding AS (
           UPDATE jobs.application_machines SET history_ordinal = history_ordinal + 1
           WHERE application_id = $2 AND device_id = $3
           RETURNING history_generation, history_ordinal, history_known, history_installed
         )
         INSERT INTO jobs.application_history_work
             (job_id, application_id, device_id, generation, ordinal, kind)
         SELECT $1, $2, $3, history_generation, history_ordinal,
                CASE WHEN $4 THEN 'remove'
                     WHEN $5 THEN CASE WHEN history_installed THEN 'back' END
                     WHEN NOT history_known THEN NULL
                     WHEN history_installed THEN 'update'
                     ELSE 'install' END
         FROM binding",
    )
    .bind(job.id)
    .bind(application)
    .bind(device)
    .bind(removal)
    .bind(job.asked.work_type == WorkType::ApplicationBack)
    .execute(conn)
    .await?;
    if saved.rows_affected() != 1 {
        return Err(Error::Invalid("the application binding changed"));
    }
    Ok(())
}

/// Verify the current installation and decide whether this report can add its watches.
pub(in crate::work::jobs) async fn installed(
    conn: &mut PgConnection,
    job: &Job,
    (application, device): (Uuid, DeviceId),
) -> Result<bool, Error> {
    let active = sqlx::query_scalar(
        "WITH work AS (
           SELECT application_id, device_id, generation
           FROM jobs.application_history_work WHERE job_id = $1
         ), installed AS (
           UPDATE jobs.application_machines AS binding
           SET history_known = true, history_installed = true
           WHERE binding.application_id = $2 AND binding.device_id = $3
             AND EXISTS (SELECT 1 FROM work
                         WHERE work.application_id = binding.application_id
                           AND work.device_id = binding.device_id
                           AND work.generation = binding.history_generation)
           RETURNING true
         )
         SELECT EXISTS (SELECT 1 FROM installed) OR (
           $4 AND NOT EXISTS (SELECT 1 FROM work)
           AND EXISTS (SELECT 1 FROM jobs.application_machines
                       WHERE application_id = $2 AND device_id = $3 AND history_legacy)
         )",
    )
    .bind(job.id)
    .bind(application)
    .bind(device)
    .bind(job.asked.work_type == WorkType::ApplicationApply)
    .fetch_one(conn)
    .await?;
    Ok(active)
}

/// Retire the stamped lifetime. A legacy removal can only finish against a pre-upgrade binding.
pub(in crate::work::jobs) async fn unbind(
    conn: &mut PgConnection,
    job: &Job,
    (application, device): (Uuid, DeviceId),
) -> Result<(), Error> {
    sqlx::query(
        "DELETE FROM jobs.application_machines AS binding
         WHERE application_id = $2 AND device_id = $3
           AND (EXISTS (SELECT 1 FROM jobs.application_history_work AS work
                        WHERE work.job_id = $1 AND work.application_id = binding.application_id
                          AND work.device_id = binding.device_id
                          AND work.generation = binding.history_generation)
                OR (binding.history_legacy AND NOT EXISTS (
                      SELECT 1 FROM jobs.application_history_work AS work WHERE work.job_id = $1)))",
    )
    .bind(job.id)
    .bind(application)
    .bind(device)
    .execute(conn)
    .await?;
    Ok(())
}
