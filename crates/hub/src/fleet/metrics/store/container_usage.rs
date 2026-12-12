//! The newest accepted container observation, with a separate Hub receipt clock (R-820).

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{ContainerUsage, ContainerUsageBatch};
use sqlx::{PgConnection, PgPool, types::Json};

use crate::{fleet::metrics::Error, ids::DeviceId};

const CURRENT_FOR: TimeDelta = TimeDelta::seconds(90);

pub(in crate::fleet::metrics) async fn write(
    conn: &mut PgConnection,
    device: DeviceId,
    sample: &ContainerUsageBatch,
    received_at: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "INSERT INTO metrics.container_usage (device_id, sample_at, received_at, items)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (device_id) DO UPDATE
         SET sample_at = excluded.sample_at, received_at = excluded.received_at, items = excluded.items
         WHERE excluded.sample_at > container_usage.sample_at",
    )
    .bind(device)
    .bind(sample.at)
    .bind(received_at)
    .bind(Json(&sample.items))
    .execute(conn)
    .await?;
    Ok(())
}

/// The current device observation for an already authorized inventory read.
/// # Errors
/// A database failure or invalid stored observation.
pub(crate) async fn current(
    db: &PgPool,
    device: DeviceId,
    now: DateTime<Utc>,
) -> Result<Option<ContainerUsageBatch>, Error> {
    let row: Option<(DateTime<Utc>, Json<Vec<ContainerUsage>>)> = sqlx::query_as(
        "SELECT sample_at, items FROM metrics.container_usage
         WHERE device_id = $1 AND received_at BETWEEN $2 AND $3",
    )
    .bind(device)
    .bind(now - CURRENT_FOR)
    .bind(now)
    .fetch_optional(db)
    .await?;
    Ok(row.map(|(at, Json(items))| ContainerUsageBatch { at, items }))
}
