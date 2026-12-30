//! The only SQL of the schema `machine_checks`: the newest report of each device (K2 1180).

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use daemon_core::wire::BatchMachineCheck;
use sqlx::{PgConnection, PgPool};

use super::{Error, model::Received};
use crate::ids::DeviceId;

#[derive(sqlx::FromRow)]
struct Kept {
    device_id: DeviceId,
    checks: serde_json::Value,
    checked_at: DateTime<Utc>,
    received_at: DateTime<Utc>,
}

/// Keeps the `machineCheck` member of the batch of `device`, in the transaction of the batch. A
/// batch with none deletes the report before it (K8 Section 4). Each batch repeats the report, so
/// one that did not change writes nothing and keeps the time `now` at which it first came.
///
/// # Errors
/// The database failed.
pub async fn record(
    conn: &mut PgConnection,
    device: DeviceId,
    report: Option<&BatchMachineCheck>,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let Some(report) = report else {
        return Ok(forget(conn, device).await?);
    };
    sqlx::query(
        "insert into machine_checks.reports (device_id, checks, checked_at, received_at)
         values ($1, $2, to_timestamp($3), $4)
         on conflict (device_id) do update set checks = excluded.checks,
             checked_at = excluded.checked_at, received_at = excluded.received_at
         where (reports.checks, reports.checked_at)
             is distinct from (excluded.checks, excluded.checked_at)",
    )
    .bind(device)
    .bind(serde_json::to_value(&report.checks)?)
    .bind(report.checked_at)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Deletes the report of `device`: its daemon sent none, or its token was replaced or revoked.
///
/// # Errors
/// The database failed.
pub async fn forget(conn: &mut PgConnection, device: DeviceId) -> Result<(), sqlx::Error> {
    sqlx::query("delete from machine_checks.reports where device_id = $1")
        .bind(device)
        .execute(conn)
        .await?;
    Ok(())
}

/// The report of each of `devices` that has one.
///
/// # Errors
/// The database failed, or a kept report does not parse.
pub async fn reports(
    db: &PgPool,
    devices: &[DeviceId],
) -> Result<HashMap<DeviceId, Received>, Error> {
    let kept: Vec<Kept> = sqlx::query_as(
        "select device_id, checks, checked_at, received_at from machine_checks.reports
         where device_id = any($1)",
    )
    .bind(devices)
    .fetch_all(db)
    .await?;
    kept.into_iter()
        .map(|row| {
            let report = BatchMachineCheck {
                checked_at: row.checked_at.timestamp(),
                checks: serde_json::from_value(row.checks)?,
            };
            let received_at = row.received_at;
            Ok((
                row.device_id,
                Received {
                    report,
                    received_at,
                },
            ))
        })
        .collect()
}
