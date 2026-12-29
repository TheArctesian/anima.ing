//! Uptime sums, read from the aggregate tables only, never from raw heartbeats (CHK-011).

use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use sqlx::PgPool;

use crate::{
    fleet::checks::{
        Error,
        uptime::{Resolution, Tally},
    },
    ids::{CheckId, DeviceId},
};

macro_rules! check_tallies {
    ($table:literal) => {
        concat!(
            "SELECT check_id, sum(up_count)::bigint, sum(down_count)::bigint, \
                    sum(degraded_count)::bigint \
             FROM checks.",
            $table,
            " WHERE check_id = ANY($1) AND bucket >= $2 AND bucket < $3 GROUP BY check_id"
        )
    };
}

const fn check_tallies_sql(resolution: Resolution) -> &'static str {
    match resolution {
        Resolution::Minute => check_tallies!("uptime_minute"),
        Resolution::Hour => check_tallies!("uptime_hour"),
        Resolution::Day => check_tallies!("uptime_day"),
    }
}

/// As [`SPLIT_TALLY_SQL`], for each check. The lateral join reads the few rows of each check by
/// the primary key; over the list of all checks the planner can scan a whole table instead.
const SPLIT_CHECK_TALLY_SQL: &str = "\
    SELECT c.id, sum(t.up)::bigint, sum(t.down)::bigint, sum(t.degraded)::bigint \
    FROM unnest($1::uuid[]) AS c(id) CROSS JOIN LATERAL ( \
        SELECT up_count AS up, down_count AS down, degraded_count AS degraded \
        FROM checks.uptime_minute WHERE check_id = c.id AND bucket >= $2 AND bucket < $3 \
        UNION ALL \
        SELECT up_count, down_count, degraded_count \
        FROM checks.uptime_hour WHERE check_id = c.id AND bucket >= $3 AND bucket < $4 \
        UNION ALL \
        SELECT up_count, down_count, degraded_count \
        FROM checks.uptime_minute WHERE check_id = c.id AND bucket >= $4 AND bucket < $5 \
    ) t GROUP BY c.id";

pub(in crate::fleet::checks) async fn check_tallies(
    db: &PgPool,
    checks: &[CheckId],
    resolution: Resolution,
    (start, end): (DateTime<Utc>, DateTime<Utc>),
) -> Result<Vec<(CheckId, Tally)>, Error> {
    let split = match resolution {
        Resolution::Minute => whole_hours(start, end),
        Resolution::Hour | Resolution::Day => None,
    };
    let query = match split {
        Some((first, last)) => sqlx::query_as(SPLIT_CHECK_TALLY_SQL)
            .bind(checks)
            .bind(start)
            .bind(first)
            .bind(last)
            .bind(end),
        None => sqlx::query_as(check_tallies_sql(resolution))
            .bind(checks)
            .bind(start)
            .bind(end),
    };
    let rows: Vec<(CheckId, i64, i64, i64)> = query.fetch_all(db).await?;
    Ok(rows
        .into_iter()
        .map(|(check, up, down, degraded)| (check, Tally { up, down, degraded }))
        .collect())
}

macro_rules! tally {
    ($table:literal) => {
        concat!(
            "SELECT c.device_id, sum(u.up_count)::bigint, sum(u.down_count)::bigint, \
                    sum(u.degraded_count)::bigint \
             FROM checks.",
            $table,
            " u JOIN checks.checks c ON c.id = u.check_id \
             WHERE c.device_id = ANY($1) AND c.type <> 'group' \
               AND u.bucket >= $2 AND u.bucket < $3 \
             GROUP BY c.device_id"
        )
    };
}

const fn tally_sql(resolution: Resolution) -> &'static str {
    match resolution {
        Resolution::Minute => tally!("uptime_minute"),
        Resolution::Hour => tally!("uptime_hour"),
        Resolution::Day => tally!("uptime_day"),
    }
}

/// A minute window read as minute edges around whole hour rows: each beat is counted once in
/// each table at ingestion, so the sums are equal (CHK-011), from about a tenth of the rows.
const SPLIT_TALLY_SQL: &str = "\
    SELECT device_id, sum(up)::bigint, sum(down)::bigint, sum(degraded)::bigint FROM ( \
        SELECT c.device_id, u.up_count AS up, u.down_count AS down, u.degraded_count AS degraded \
        FROM checks.uptime_minute u JOIN checks.checks c ON c.id = u.check_id \
        WHERE c.device_id = ANY($1) AND c.type <> 'group' AND u.bucket >= $2 AND u.bucket < $3 \
        UNION ALL \
        SELECT c.device_id, u.up_count, u.down_count, u.degraded_count \
        FROM checks.uptime_hour u JOIN checks.checks c ON c.id = u.check_id \
        WHERE c.device_id = ANY($1) AND c.type <> 'group' AND u.bucket >= $3 AND u.bucket < $4 \
        UNION ALL \
        SELECT c.device_id, u.up_count, u.down_count, u.degraded_count \
        FROM checks.uptime_minute u JOIN checks.checks c ON c.id = u.check_id \
        WHERE c.device_id = ANY($1) AND c.type <> 'group' AND u.bucket >= $4 AND u.bucket < $5 \
    ) t GROUP BY device_id";

/// The first and the last whole hour inside `[start, end)`, when there is one.
fn whole_hours(start: DateTime<Utc>, end: DateTime<Utc>) -> Option<(DateTime<Utc>, DateTime<Utc>)> {
    let hour = TimeDelta::hours(1);
    let floor = start.duration_trunc(hour).ok()?;
    let first = if floor < start { floor + hour } else { floor };
    let last = end.duration_trunc(hour).ok()?;
    (first < last).then_some((first, last))
}

pub(in crate::fleet::checks) async fn tallies(
    db: &PgPool,
    devices: &[DeviceId],
    resolution: Resolution,
    (start, end): (DateTime<Utc>, DateTime<Utc>),
) -> Result<Vec<(DeviceId, Tally)>, Error> {
    if matches!(resolution, Resolution::Minute)
        && let Some((first, last)) = whole_hours(start, end)
    {
        let rows: Vec<(DeviceId, i64, i64, i64)> = sqlx::query_as(SPLIT_TALLY_SQL)
            .bind(devices)
            .bind(start)
            .bind(first)
            .bind(last)
            .bind(end)
            .fetch_all(db)
            .await?;
        return Ok(rows
            .into_iter()
            .map(|(device, up, down, degraded)| (device, Tally { up, down, degraded }))
            .collect());
    }
    let rows: Vec<(DeviceId, i64, i64, i64)> = sqlx::query_as(tally_sql(resolution))
        .bind(devices)
        .bind(start)
        .bind(end)
        .fetch_all(db)
        .await?;
    Ok(rows
        .into_iter()
        .map(|(device, up, down, degraded)| (device, Tally { up, down, degraded }))
        .collect())
}
