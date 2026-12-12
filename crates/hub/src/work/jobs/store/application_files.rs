//! The device binding and one-use encrypted inputs of a managed application.
use sqlx::PgConnection;
use uuid::Uuid;

use super::{DeviceId, Error, JobId};

pub(in crate::work::jobs) async fn bind(
    conn: &mut PgConnection,
    application: Uuid,
    device: DeviceId,
) -> Result<bool, Error> {
    if bind_fresh(conn, application, device).await? {
        Ok(true)
    } else {
        bound(conn, application, device).await
    }
}

/// Reserve a fresh application binding. A preexisting application always conflicts.
pub(in crate::work::jobs) async fn bind_fresh(
    conn: &mut PgConnection,
    application: Uuid,
    device: DeviceId,
) -> Result<bool, Error> {
    let inserted = sqlx::query(
        "INSERT INTO jobs.application_machines (application_id, device_id)
         VALUES ($1, $2) ON CONFLICT (application_id) DO NOTHING",
    )
    .bind(application)
    .bind(device)
    .execute(conn)
    .await?;
    Ok(inserted.rows_affected() == 1)
}

pub(in crate::work::jobs) async fn bound(
    conn: &mut PgConnection,
    application: Uuid,
    device: DeviceId,
) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM jobs.application_machines
         WHERE application_id = $1 AND device_id = $2)",
    )
    .bind(application)
    .bind(device)
    .fetch_one(conn)
    .await?)
}

pub(in crate::work::jobs) async fn bound_locked(
    conn: &mut PgConnection,
    application: Uuid,
    device: DeviceId,
) -> Result<bool, Error> {
    let id: Option<Uuid> = sqlx::query_scalar(
        "SELECT application_id FROM jobs.application_machines
         WHERE application_id = $1 AND device_id = $2 FOR SHARE",
    )
    .bind(application)
    .bind(device)
    .fetch_optional(conn)
    .await?;
    Ok(id.is_some())
}

pub(in crate::work::jobs) async fn insert(
    conn: &mut PgConnection,
    job: JobId,
    purpose: &str,
    sealed: &[u8],
) -> Result<(), Error> {
    sqlx::query("INSERT INTO jobs.application_files (job_id, purpose, sealed) VALUES ($1, $2, $3)")
        .bind(job)
        .bind(purpose)
        .bind(sealed)
        .execute(conn)
        .await?;
    Ok(())
}

pub(in crate::work::jobs) async fn take(
    conn: &mut PgConnection,
    job: JobId,
    purpose: &str,
) -> Result<Option<Vec<u8>>, Error> {
    Ok(sqlx::query_scalar(
        "DELETE FROM jobs.application_files WHERE job_id = $1 AND purpose = $2 RETURNING sealed",
    )
    .bind(job)
    .bind(purpose)
    .fetch_optional(conn)
    .await?)
}

pub(super) async fn clear(conn: &mut PgConnection, job: JobId) -> Result<(), Error> {
    sqlx::query("DELETE FROM jobs.application_files WHERE job_id = $1")
        .bind(job)
        .execute(conn)
        .await?;
    Ok(())
}

/// The machine that a managed application is bound to.
pub(in crate::work::jobs) async fn machine_of(
    conn: &mut PgConnection,
    application: Uuid,
) -> Result<Option<DeviceId>, Error> {
    Ok(sqlx::query_scalar(
        "SELECT device_id FROM jobs.application_machines WHERE application_id = $1",
    )
    .bind(application)
    .fetch_optional(conn)
    .await?)
}

/// After a removal that ended well, the application can be installed on any machine again.
pub(super) async fn unbind(
    conn: &mut PgConnection,
    application: Uuid,
    device: DeviceId,
) -> Result<(), Error> {
    sqlx::query(
        "DELETE FROM jobs.application_machines WHERE application_id = $1 AND device_id = $2",
    )
    .bind(application)
    .bind(device)
    .execute(conn)
    .await?;
    Ok(())
}

/// What a queued apply publishes (HOST-008): its services and its ports past the machine.
pub(in crate::work::jobs) async fn insert_watch(
    conn: &mut PgConnection,
    job: JobId,
    (services, ports): (&[String], serde_json::Value),
) -> Result<(), Error> {
    sqlx::query("INSERT INTO jobs.application_watch (job_id, services, ports) VALUES ($1, $2, $3)")
        .bind(job)
        .bind(services)
        .bind(ports)
        .execute(conn)
        .await?;
    Ok(())
}

pub(in crate::work::jobs) async fn watch(
    conn: &mut PgConnection,
    job: JobId,
) -> Result<Option<(Vec<String>, serde_json::Value)>, Error> {
    Ok(
        sqlx::query_as("SELECT services, ports FROM jobs.application_watch WHERE job_id = $1")
            .bind(job)
            .fetch_optional(conn)
            .await?,
    )
}
