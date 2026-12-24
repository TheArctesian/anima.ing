/// Every column of a check, in the order `CheckRow` reads them.
macro_rules! check_columns {
    () => {
        "id, device_id, parent_id, type, name, interval_seconds, retries, \
         retry_interval_seconds, degraded_threshold_ms, invert, paused, config, created_at, \
         updated_at, status, failures, next_due_at, last_beat_at, cert_not_after, \
         domain_not_after, resolved_ip, push_token"
    };
}

macro_rules! select_check {
    ($($tail:expr),*) => {
        concat!("SELECT ", check_columns!(), " FROM checks.checks ", $($tail),*)
    };
}

mod attempts;
mod beats;
mod defaults;
mod heartbeats;
pub(super) mod repairs;
mod retention;
mod rows;
mod sealed;
mod snmp;
mod uptime;
mod writes;

use std::{collections::HashMap, net::IpAddr};

use chrono::{DateTime, Utc};
use sqlx::{PgExecutor, PgPool};

use super::{
    Error,
    model::{Check, Due, Missing},
    status::Standing,
};
use crate::ids::{CheckId, DeviceId};

pub(super) use attempts::record_attempt;
pub(super) use beats::record_beat;
pub(super) use defaults::{read as read_defaults, write as write_defaults};
#[cfg(test)]
pub(in crate::fleet::checks) use heartbeats::{LATEST_SQL, PAGES_SQL};
pub(super) use heartbeats::{
    latest as latest_heartbeats, pages as heartbeat_pages, recent as recent_beats,
};
pub(super) use retention::{
    create_days_ahead, delete_orphan_heartbeats, drop_heartbeat_days_before, trim_aggregates,
};
use rows::{CheckRow, StandingRow, to_checks};
#[cfg(test)]
pub(in crate::fleet::checks) use sealed::{open_http, open_snmp};
pub(super) use sealed::{seal_http, seal_snmp};
pub(super) use snmp::{forget_snmp_secrets, load_snmp_secrets};
pub(super) use uptime::{check_tallies, tallies};
pub(super) use writes::{
    Change, Current, Insert, delete, insert, load_http_secrets, lock, set_next_due, set_paused,
    update,
};

pub(super) async fn fetch<'e>(db: impl PgExecutor<'e>, id: CheckId) -> Result<Check, Error> {
    let row = sqlx::query_as::<_, CheckRow>(select_check!("WHERE id = $1"))
        .bind(id)
        .fetch_optional(db)
        .await?
        .ok_or(Error::NotFound(Missing::Check(id)))?;
    Check::try_from(row)
}

pub(super) async fn fetch_many(db: &PgPool, ids: &[CheckId]) -> Result<Vec<Check>, Error> {
    let rows = sqlx::query_as(select_check!("WHERE id = ANY($1)"))
        .bind(ids)
        .fetch_all(db)
        .await?;
    to_checks(rows)
}

/// Locked until the caller's transaction ends, so an audit entry compares against a fixed row.
pub(super) async fn fetch_for_update(
    conn: &mut sqlx::PgConnection,
    id: CheckId,
) -> Result<Check, Error> {
    let row = sqlx::query_as::<_, CheckRow>(select_check!("WHERE id = $1 FOR UPDATE"))
        .bind(id)
        .fetch_optional(conn)
        .await?
        .ok_or(Error::NotFound(Missing::Check(id)))?;
    Check::try_from(row)
}

/// Locked until the caller's transaction ends; a child another transaction moves is waited for.
pub(super) async fn children_for_update(
    conn: &mut sqlx::PgConnection,
    group: CheckId,
) -> Result<Vec<CheckId>, Error> {
    let ids = sqlx::query_scalar(
        "SELECT id FROM checks.checks WHERE parent_id = $1 ORDER BY id FOR UPDATE",
    )
    .bind(group)
    .fetch_all(conn)
    .await?;
    Ok(ids)
}

pub(super) async fn grouped_by_devices(
    db: &PgPool,
    devices: &[DeviceId],
) -> Result<HashMap<DeviceId, Vec<Check>>, Error> {
    let mut grouped: HashMap<DeviceId, Vec<Check>> = HashMap::new();
    for check in by_devices(db, devices).await? {
        grouped.entry(check.device).or_default().push(check);
    }
    Ok(grouped)
}

pub(super) async fn by_devices(db: &PgPool, devices: &[DeviceId]) -> Result<Vec<Check>, Error> {
    let rows = sqlx::query_as(select_check!(
        "WHERE device_id = ANY($1) ORDER BY device_id, name COLLATE \"C\", id"
    ))
    .bind(devices)
    .fetch_all(db)
    .await?;
    to_checks(rows)
}

pub(super) async fn http_urls(
    db: &PgPool,
    devices: &[DeviceId],
) -> Result<HashMap<DeviceId, Vec<(CheckId, String)>>, sqlx::Error> {
    let rows: Vec<(DeviceId, CheckId, String)> = sqlx::query_as(
        "SELECT device_id, id, config ->> 'url' FROM checks.checks \
         WHERE device_id = ANY($1) AND type = 'http' AND config ->> 'url' IS NOT NULL \
         ORDER BY device_id, name COLLATE \"C\", id",
    )
    .bind(devices)
    .fetch_all(db)
    .await?;
    let mut grouped: HashMap<DeviceId, Vec<(CheckId, String)>> = HashMap::new();
    for (device, check, url) in rows {
        grouped.entry(device).or_default().push((check, url));
    }
    Ok(grouped)
}

pub(super) async fn has_container(
    conn: &mut sqlx::PgConnection,
    device: DeviceId,
    container: &str,
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM checks.checks \
         WHERE device_id = $1 AND type = 'docker' AND config ->> 'container' = $2)",
    )
    .bind(device)
    .bind(container)
    .fetch_one(conn)
    .await
}

pub(super) async fn standings(db: &PgPool, devices: &[DeviceId]) -> Result<Vec<Standing>, Error> {
    let rows: Vec<StandingRow> = sqlx::query_as(
        "SELECT id, device_id, parent_id, type, paused, status FROM checks.checks \
         WHERE device_id = ANY($1)",
    )
    .bind(devices)
    .fetch_all(db)
    .await?;
    rows.into_iter().map(Standing::try_from).collect()
}

pub(super) async fn devices_of(
    db: &PgPool,
    checks: &[CheckId],
) -> Result<Vec<(CheckId, DeviceId)>, Error> {
    let rows = sqlx::query_as("SELECT id, device_id FROM checks.checks WHERE id = ANY($1)")
        .bind(checks)
        .fetch_all(db)
        .await?;
    Ok(rows)
}

pub(super) async fn by_push_token(db: &PgPool, token: &str) -> Result<Option<Check>, Error> {
    let row = sqlx::query_as::<_, CheckRow>(select_check!("WHERE push_token = $1"))
        .bind(token)
        .fetch_optional(db)
        .await?;
    row.map(Check::try_from).transpose()
}

/// A check with no due time keeps none.
pub(super) async fn postpone_push_named(
    db: &PgPool,
    name: &str,
    now: DateTime<Utc>,
) -> Result<(), Error> {
    sqlx::query(
        "UPDATE checks.checks SET next_due_at = $2 + make_interval(secs => interval_seconds) \
         WHERE type = 'push' AND name = $1 AND NOT paused \
           AND next_due_at < $2 + make_interval(secs => interval_seconds)",
    )
    .bind(name)
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}

pub(super) async fn push_check_named(
    conn: &mut sqlx::PgConnection,
    device: DeviceId,
    name: &str,
) -> Result<Option<CheckId>, Error> {
    let id = sqlx::query_scalar(
        "SELECT id FROM checks.checks WHERE device_id = $1 AND type = 'push' AND name = $2 \
         ORDER BY created_at, id LIMIT 1",
    )
    .bind(device)
    .bind(name)
    .fetch_optional(conn)
    .await?;
    Ok(id)
}

/// The update check of `device` (R-908 item 1); a device has at most one.
pub(super) async fn update_check(
    conn: &mut sqlx::PgConnection,
    device: DeviceId,
) -> Result<Option<CheckId>, Error> {
    let id =
        sqlx::query_scalar("SELECT id FROM checks.checks WHERE device_id = $1 AND type = 'update'")
            .bind(device)
            .fetch_optional(conn)
            .await?;
    Ok(id)
}

/// Removes the update check of `device`, when it has one.
pub(super) async fn remove_update_check(
    conn: &mut sqlx::PgConnection,
    device: DeviceId,
) -> Result<(), Error> {
    sqlx::query("DELETE FROM checks.checks WHERE device_id = $1 AND type = 'update'")
        .bind(device)
        .execute(conn)
        .await?;
    Ok(())
}

/// Only ICMP, TCP and TLS checks probe the device's own host; HTTP and DNS can name another.
pub(super) async fn resolved_ips(
    db: &PgPool,
    devices: &[DeviceId],
) -> Result<HashMap<DeviceId, IpAddr>, Error> {
    let rows: Vec<(DeviceId, IpAddr)> = sqlx::query_as(
        "SELECT DISTINCT ON (device_id) device_id, resolved_ip FROM checks.checks \
         WHERE device_id = ANY($1) AND type IN ('icmp', 'tcp', 'tls') \
         AND resolved_ip IS NOT NULL AND last_beat_at IS NOT NULL \
         ORDER BY device_id, last_beat_at DESC, id",
    )
    .bind(devices)
    .fetch_all(db)
    .await?;
    Ok(rows.into_iter().collect())
}

/// Groups are never probed, so they are never due.
pub(super) async fn due(db: &PgPool, now: DateTime<Utc>, limit: u32) -> Result<Vec<Due>, Error> {
    let rows: Vec<CheckRow> = sqlx::query_as(select_check!(
        "WHERE NOT paused AND type NOT IN ('group', 'update') AND (next_due_at IS NULL OR next_due_at <= $1) \
         ORDER BY next_due_at NULLS FIRST, id LIMIT $2"
    ))
    .bind(now)
    .bind(i64::from(limit))
    .fetch_all(db)
    .await?;
    rows.into_iter().map(CheckRow::into_due).collect()
}

pub(super) async fn devices_beaten_since(
    db: &PgPool,
    since: DateTime<Utc>,
) -> Result<Vec<DeviceId>, Error> {
    Ok(
        sqlx::query_scalar("SELECT DISTINCT device_id FROM checks.checks WHERE last_beat_at >= $1")
            .bind(since)
            .fetch_all(db)
            .await?,
    )
}
