//! Heartbeat reads: the raw results of one check, newest first (CHK-003).

use chrono::{DateTime, Utc};
use sqlx::PgPool;

use super::rows::status_of;
use crate::{
    fleet::checks::{Error, model::Heartbeat},
    ids::{CheckId, DeviceId},
};

/// The primary key `(check_id, at)` lets each lateral scan stop after `$3` rows (API-005).
pub(in crate::fleet::checks) const PAGES_SQL: &str = "\
    SELECT c.id, h.at, h.status, h.response_time_ms, h.message \
    FROM unnest($1::uuid[]) AS c(id) \
    CROSS JOIN LATERAL ( \
        SELECT at, status, response_time_ms, message FROM checks.heartbeats \
        WHERE check_id = c.id AND at < COALESCE($2::timestamptz, 'infinity') \
        ORDER BY at DESC LIMIT $3) h \
    ORDER BY c.id, h.at DESC";

/// The newest `$2` beats of each device over all its checks: each check's scan of the primary key
/// stops after `$2` rows, then the device keeps the newest `$2` of them (API-005).
const RECENT_SQL: &str = "\
    SELECT d.id, b.check_id, b.at, b.status, b.response_time_ms, b.message \
    FROM unnest($1::uuid[]) AS d(id) \
    CROSS JOIN LATERAL ( \
        SELECT c.id AS check_id, h.at, h.status, h.response_time_ms, h.message \
        FROM checks.checks c \
        CROSS JOIN LATERAL ( \
            SELECT at, status, response_time_ms, message FROM checks.heartbeats \
            WHERE check_id = c.id ORDER BY at DESC LIMIT $2) h \
        WHERE c.device_id = d.id \
        ORDER BY h.at DESC, c.id LIMIT $2) b \
    ORDER BY d.id, b.at DESC, b.check_id";

pub(in crate::fleet::checks) const LATEST_SQL: &str = "\
    SELECT c.id, h.at, h.status, h.response_time_ms, h.message \
    FROM unnest($1::uuid[]) AS c(id) \
    CROSS JOIN LATERAL ( \
        SELECT at, status, response_time_ms, message FROM checks.heartbeats \
        WHERE check_id = c.id ORDER BY at DESC LIMIT 1) h";

type Row = (DateTime<Utc>, String, Option<i32>, Option<String>);

fn heartbeat((at, status, response_time_ms, message): Row) -> Result<Heartbeat, Error> {
    Ok(Heartbeat {
        at,
        status: status_of(&status)?,
        response_time_ms: response_time_ms.and_then(|ms| u32::try_from(ms).ok()),
        message,
    })
}

/// The primary key makes `at` unique per check, so it is the cursor.
pub(in crate::fleet::checks) async fn pages(
    db: &PgPool,
    checks: &[CheckId],
    before: Option<DateTime<Utc>>,
    limit: i64,
) -> Result<Vec<(CheckId, Heartbeat)>, Error> {
    type Paged = (CheckId, DateTime<Utc>, String, Option<i32>, Option<String>);
    let rows: Vec<Paged> = sqlx::query_as(PAGES_SQL)
        .bind(checks)
        .bind(before)
        .bind(limit)
        .fetch_all(db)
        .await?;
    rows.into_iter()
        .map(|(check, at, status, ms, message)| Ok((check, heartbeat((at, status, ms, message))?)))
        .collect()
}

pub(in crate::fleet::checks) async fn latest(
    db: &PgPool,
    checks: &[CheckId],
) -> Result<Vec<(CheckId, Heartbeat)>, Error> {
    type Latest = (CheckId, DateTime<Utc>, String, Option<i32>, Option<String>);
    let rows: Vec<Latest> = sqlx::query_as(LATEST_SQL)
        .bind(checks)
        .fetch_all(db)
        .await?;
    rows.into_iter()
        .map(|(check, at, status, ms, message)| Ok((check, heartbeat((at, status, ms, message))?)))
        .collect()
}

/// The newest `limit` beats of each device over all its checks, newest first, with the check of
/// each; a device with no beat has no row.
pub(in crate::fleet::checks) async fn recent(
    db: &PgPool,
    devices: &[DeviceId],
    limit: i64,
) -> Result<Vec<(DeviceId, CheckId, Heartbeat)>, Error> {
    type Recent = (
        DeviceId,
        CheckId,
        DateTime<Utc>,
        String,
        Option<i32>,
        Option<String>,
    );
    let rows: Vec<Recent> = sqlx::query_as(RECENT_SQL)
        .bind(devices)
        .bind(limit)
        .fetch_all(db)
        .await?;
    rows.into_iter()
        .map(|(device, check, at, status, ms, message)| {
            Ok((device, check, heartbeat((at, status, ms, message))?))
        })
        .collect()
}
