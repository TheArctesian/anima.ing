//! The list of adopted projects of each machine (K10 Section 7, "The adopted list").
use chrono::{DateTime, Utc};
use daemon_core::wire::AdoptedList;
use sqlx::{PgConnection, PgPool};

use crate::ids::DeviceId;
use crate::work::jobs::Error;

/// Replace the list of the device, and write only when it differs (SF-NEW-h16load).
pub(in crate::work::jobs) async fn save(
    conn: &mut PgConnection,
    device: DeviceId,
    (list, now): (&AdoptedList, DateTime<Utc>),
) -> Result<(), Error> {
    let projects = serde_json::to_value(&list.projects).map_err(|_| Error::Unreadable)?;
    sqlx::query(
        "INSERT INTO jobs.adopted_lists (device_id, complete, projects, reported_at)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (device_id) DO UPDATE
           SET complete = EXCLUDED.complete, projects = EXCLUDED.projects,
               reported_at = EXCLUDED.reported_at
         WHERE jobs.adopted_lists.complete IS DISTINCT FROM EXCLUDED.complete
            OR jobs.adopted_lists.projects IS DISTINCT FROM EXCLUDED.projects",
    )
    .bind(device)
    .bind(list.complete)
    .bind(projects)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Forget the list when the machine says that "Manage applications" is off.
pub(in crate::work::jobs) async fn forget(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<(), Error> {
    sqlx::query("DELETE FROM jobs.adopted_lists WHERE device_id = $1")
        .bind(device)
        .execute(conn)
        .await?;
    Ok(())
}

/// The last list that the device reported; `None` when it sent none.
pub(in crate::work::jobs) async fn of(
    db: &PgPool,
    device: DeviceId,
) -> Result<Option<AdoptedList>, Error> {
    let row: Option<(bool, serde_json::Value)> =
        sqlx::query_as("SELECT complete, projects FROM jobs.adopted_lists WHERE device_id = $1")
            .bind(device)
            .fetch_optional(db)
            .await?;
    row.map(|(complete, projects)| {
        Ok(AdoptedList {
            complete,
            projects: serde_json::from_value(projects).map_err(|_| Error::Unreadable)?,
        })
    })
    .transpose()
}
