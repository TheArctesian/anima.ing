//! The only SQL of the schema `os_updates`: the newest report of the Anima OS updater of each
//! device and its update history (K2 3304; R-905; AOS-034, AOS-046).

use std::collections::HashMap;

use chrono::{DateTime, Utc};
use daemon_core::wire::BatchOsUpdate;
use sqlx::{PgConnection, PgPool};

use super::{
    Error,
    model::{DeviceOsUpdate, OsUpdateHistoryEntry, OsUpdateResult},
    report::{self, NewEntry},
};
use crate::ids::DeviceId;

/// The entries of the history that the hub keeps for each device.
const KEPT_ENTRIES: i64 = 100;

#[derive(sqlx::FromRow)]
struct Kept {
    device_id: DeviceId,
    report: serde_json::Value,
    received_at: DateTime<Utc>,
}

impl Kept {
    fn served(self) -> Result<(DeviceId, DeviceOsUpdate), Error> {
        let report: BatchOsUpdate = serde_json::from_value(self.report)?;
        Ok((self.device_id, report::served(&report, self.received_at)))
    }
}

#[derive(sqlx::FromRow)]
struct Entry {
    at: DateTime<Utc>,
    version: String,
    result: String,
    previous: Option<String>,
    recorded_at: DateTime<Utc>,
}

/// Keeps the `osUpdate` member of the batch that `device` sent at `now`, in the transaction of the
/// batch: a report replaces the one before and may add an entry to the history; no report clears
/// the report and keeps the history and the release that the hub knew (K8 Section 4).
///
/// # Errors
/// The database failed.
pub async fn record(
    conn: &mut PgConnection,
    device: DeviceId,
    report: Option<&BatchOsUpdate>,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    let Some(report) = report else {
        return Ok(forget(conn, device).await?);
    };
    let known: Option<Option<String>> = sqlx::query_scalar(
        "select release from os_updates.reports where device_id = $1 for update",
    )
    .bind(device)
    .fetch_optional(&mut *conn)
    .await?;
    let newest: Option<(String, String)> = sqlx::query_as(
        "select version, result from os_updates.history where device_id = $1
         order by recorded_at desc, id desc limit 1",
    )
    .bind(device)
    .fetch_optional(&mut *conn)
    .await?;
    let newest = newest
        .as_ref()
        .map(|(version, result)| (version.as_str(), OsUpdateResult::parse(result)));
    if let Some(entry) = report::history_entry(newest, known.flatten().as_deref(), report) {
        add_entry(conn, device, &entry, now).await?;
    }
    sqlx::query(
        "insert into os_updates.reports (device_id, report, received_at, release)
         values ($1, $2, $3, $4)
         on conflict (device_id) do update set report = excluded.report,
             received_at = excluded.received_at,
             release = coalesce(excluded.release, os_updates.reports.release)",
    )
    .bind(device)
    .bind(serde_json::to_value(report)?)
    .bind(now)
    .bind(report.release.as_deref())
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// Clears the report of `device` and keeps its history: its daemon sent a batch with none, or a
/// new daemon token replaced the one before, so no report stands (K8 Section 4).
///
/// # Errors
/// The database failed.
pub async fn forget(conn: &mut PgConnection, device: DeviceId) -> Result<(), sqlx::Error> {
    sqlx::query(
        "update os_updates.reports set report = null where device_id = $1 and report is not null",
    )
    .bind(device)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

async fn add_entry(
    conn: &mut PgConnection,
    device: DeviceId,
    entry: &NewEntry,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "insert into os_updates.history (id, device_id, at, version, result, previous, recorded_at)
         values ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(uuid::Uuid::now_v7())
    .bind(device)
    .bind(entry.at)
    .bind(&entry.version)
    .bind(entry.result.as_str())
    .bind(entry.previous.as_deref())
    .bind(now)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "delete from os_updates.history where device_id = $1 and id not in (
             select id from os_updates.history where device_id = $1
             order by recorded_at desc, id desc limit $2)",
    )
    .bind(device)
    .bind(KEPT_ENTRIES)
    .execute(&mut *conn)
    .await?;
    Ok(())
}

/// The newest report of each of `devices` that has one.
///
/// # Errors
/// The database failed, or a stored report does not parse.
pub async fn reports(
    db: &PgPool,
    devices: &[DeviceId],
) -> Result<HashMap<DeviceId, DeviceOsUpdate>, Error> {
    let kept: Vec<Kept> = sqlx::query_as(
        "select device_id, report, received_at from os_updates.reports
         where device_id = any($1) and report is not null",
    )
    .bind(devices)
    .fetch_all(db)
    .await?;
    kept.into_iter().map(Kept::served).collect()
}

/// Each device that has a report, with it, in the order of the device IDs.
///
/// # Errors
/// The database failed, or a stored report does not parse.
pub async fn fleet(db: &PgPool) -> Result<Vec<(DeviceId, DeviceOsUpdate)>, Error> {
    let kept: Vec<Kept> = sqlx::query_as(
        "select device_id, report, received_at from os_updates.reports
         where report is not null order by device_id",
    )
    .fetch_all(db)
    .await?;
    kept.into_iter().map(Kept::served).collect()
}

/// The newest `first` entries of the update history of `device`, newest first (AOS-034).
///
/// # Errors
/// The database failed.
pub async fn history(
    db: &PgPool,
    device: DeviceId,
    first: i64,
) -> Result<Vec<OsUpdateHistoryEntry>, Error> {
    let entries: Vec<Entry> = sqlx::query_as(
        "select at, version, result, previous, recorded_at from os_updates.history
         where device_id = $1 order by recorded_at desc, id desc limit $2",
    )
    .bind(device)
    .bind(first)
    .fetch_all(db)
    .await?;
    Ok(entries
        .into_iter()
        .map(|entry| OsUpdateHistoryEntry {
            at: entry.at,
            version: entry.version,
            result: OsUpdateResult::parse(&entry.result),
            previous: entry.previous,
            recorded_at: entry.recorded_at,
        })
        .collect())
}
