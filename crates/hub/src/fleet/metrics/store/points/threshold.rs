//! Bounded evidence from the exact device and the current opted-in collection generation.

mod final_fence;
mod fixture_profile;

pub use final_fence::{threshold_fixture_decision_is_current, threshold_fixture_scope_retired};
pub(crate) use fixture_profile::{
    FixtureProfile, lock_fixture_profile, source_uses_fixture_profile, start_collection,
};

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::PointValue;
use crate::{
    clock::Clock,
    fleet::{devices, metrics::Error},
    ids::DeviceId,
};

pub(in crate::fleet::metrics) const SEAL_GRACE: TimeDelta = TimeDelta::seconds(20);

/// The only device summaries that can contribute threshold evidence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThresholdMetric {
    Cpu,
    Memory,
}

impl ThresholdMetric {
    const fn name(self) -> &'static str {
        match self {
            Self::Cpu => "cpu_percent",
            Self::Memory => "memory_percent",
        }
    }
}

/// A sealed three-minute decision input. Missing minutes and summaries remain explicit.
#[derive(Debug, PartialEq, Eq)]
pub struct ThresholdWindow {
    pub generation: Uuid,
    pub ends_at: DateTime<Utc>,
    pub minute_sums: [Option<i64>; 3],
    pub observed_slots: u8,
}

pub(in crate::fleet::metrics) async fn lock_sources(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<bool, sqlx::Error> {
    let rows: Vec<Uuid> = sqlx::query_scalar(
        "SELECT generation FROM metrics.threshold_sources
         WHERE device_id = $1 ORDER BY kind FOR UPDATE",
    )
    .bind(device)
    .fetch_all(conn)
    .await?;
    Ok(!rows.is_empty())
}

pub(in crate::fleet::metrics) async fn current_generations(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Option<(Uuid, Uuid)>, Error> {
    let source = devices::threshold_source_generation(conn, device)
        .await
        .map_err(|error| match error {
            devices::Error::Database(database) => Error::Database(database),
            devices::Error::NotFound(_) => Error::NoDevice,
            _ => Error::Unreadable,
        })?;
    let enrolled: Option<Uuid> = sqlx::query_scalar(
        "SELECT threshold_enrollment_generation FROM metrics.daemons WHERE device_id = $1 FOR UPDATE",
    )
    .bind(device)
    .fetch_optional(conn)
    .await?;
    Ok(enrolled.map(|enrollment| (source, enrollment)))
}

pub(in crate::fleet::metrics) async fn admit(
    conn: &mut PgConnection,
    device: DeviceId,
    (device_epoch, enrollment): (Uuid, Uuid),
    (values, now): (&[PointValue], DateTime<Utc>),
) -> Result<(), sqlx::Error> {
    let (mut kinds, mut endpoints, mut amounts) = (Vec::new(), Vec::new(), Vec::new());
    for value in values {
        let sample = &value.sample;
        let kind = sample.kind.as_str();
        if sample.label.is_empty()
            && matches!(kind, "cpu_percent" | "memory_percent")
            && (0.0..=100.0).contains(&sample.value)
        {
            kinds.push(kind);
            endpoints.push(value.at);
            amounts.push(scaled(sample.value));
        }
    }
    if kinds.is_empty() {
        return Ok(());
    }
    let eligible: Vec<Uuid> = sqlx::query_scalar(
        "WITH eligible AS (
            UPDATE metrics.threshold_sources SET clock_floor = $4
            WHERE device_id = $1 AND device_generation = $2 AND enrollment_generation = $3
              AND clock_floor <= $4
            RETURNING generation, kind, enabled_at, sealed_through
         ), admitted AS (
         INSERT INTO metrics.threshold_slots (generation, endpoint, received_at, value)
         SELECT e.generation, p.at, $4, p.value
         FROM eligible e JOIN unnest($5::text[], $6::timestamptz[], $7::int[]) p(kind, at, value)
             ON e.kind = p.kind
         WHERE p.at <= $4 AND p.at - interval '10 seconds' >= e.enabled_at
           AND (e.sealed_through IS NULL OR p.at > e.sealed_through)
           AND $4 < date_trunc('minute', p.at - interval '1 microsecond', 'UTC') + interval '80 seconds'
         ON CONFLICT DO NOTHING
         ) SELECT generation FROM eligible",
    )
    .bind(device)
    .bind(device_epoch)
    .bind(enrollment)
    .bind(now)
    .bind(kinds)
    .bind(endpoints)
    .bind(amounts)
    .fetch_all(&mut *conn)
    .await?;
    prune(conn, &eligible, now).await
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "admit bounds the percentage and explicitly rounds it"
)]
fn scaled(percent: f64) -> i32 {
    (percent * 10_000.0).round_ties_even() as i32
}

async fn prune(
    conn: &mut PgConnection,
    fenced: &[Uuid],
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    if fenced.is_empty() {
        return Ok(());
    }
    sqlx::query(
        "DELETE FROM metrics.threshold_slots WHERE generation = ANY($1)
           AND endpoint <= date_trunc('minute', $2::timestamptz, 'UTC') - interval '6 minutes'",
    )
    .bind(fenced)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}

/// Expires old evidence even when the source never sends another batch.
pub(in crate::fleet::metrics) async fn prune_idle(
    db: &PgPool,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "WITH expired AS (
            SELECT source.generation FROM metrics.threshold_sources AS source
            WHERE EXISTS (SELECT 1 FROM metrics.threshold_slots AS slot
                          WHERE slot.generation = source.generation
                            AND slot.endpoint <= date_trunc('minute', $1::timestamptz, 'UTC') - interval '6 minutes')
            ORDER BY source.device_id, source.kind LIMIT 128 FOR UPDATE OF source SKIP LOCKED
         ), fenced AS (
            UPDATE metrics.threshold_sources AS source
            SET clock_floor = GREATEST(source.clock_floor, $1)
            FROM expired WHERE source.generation = expired.generation
            RETURNING source.generation
         )
         DELETE FROM metrics.threshold_slots AS slot USING fenced
         WHERE slot.generation = fenced.generation
           AND slot.endpoint <= date_trunc('minute', $1::timestamptz, 'UTC') - interval '6 minutes'",
    )
    .bind(now)
    .execute(db)
    .await?;
    Ok(())
}

#[derive(sqlx::FromRow)]
struct Minute {
    offset: i32,
    total: i64,
    slots: i64,
}

/// Seals and projects only the newest eligible window, within the caller's transaction.
///
/// # Errors
/// An exact device or the metrics database could not be checked.
pub async fn seal_threshold_window(
    conn: &mut PgConnection,
    (device, metric): (DeviceId, ThresholdMetric),
    (generation, clock): (Uuid, &dyn Clock),
) -> Result<Option<ThresholdWindow>, Error> {
    if !cfg!(any(test, feature = "test-support")) {
        return Ok(None);
    }
    match devices::lock_metrics_source(conn, device).await {
        Ok(devices::MetricsSource::Daemon) => {}
        Ok(_) | Err(devices::Error::NotFound(_)) => return Ok(None),
        Err(devices::Error::Database(database)) => return Err(Error::Database(database)),
        Err(_) => return Err(Error::Unreadable),
    }
    let Some((source, enrolled)) = current_generations(conn, device).await? else {
        return Ok(None);
    };
    if !lock_sources(conn, device).await? {
        return Ok(None);
    }
    let now = clock.now();
    let Some(ends_at) = newest_seal_ready_end(now) else {
        return Ok(None);
    };
    if !seal(
        conn,
        (device, metric),
        (generation, source, enrolled),
        (ends_at, now),
    )
    .await?
    {
        return Ok(None);
    }
    Ok(Some(window(conn, generation, ends_at).await?))
}

fn newest_seal_ready_end(now: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let ended = now - SEAL_GRACE;
    let minute = ended.timestamp().div_euclid(60) * 60;
    DateTime::<Utc>::from_timestamp(minute, 0)
}

async fn seal(
    conn: &mut PgConnection,
    (device, metric): (DeviceId, ThresholdMetric),
    (generation, source, enrolled): (Uuid, Uuid, Uuid),
    (ends_at, now): (DateTime<Utc>, DateTime<Utc>),
) -> Result<bool, sqlx::Error> {
    let written = sqlx::query(
        "UPDATE metrics.threshold_sources
         SET sealed_through = GREATEST(sealed_through, $6), clock_floor = $7
         WHERE device_id = $1 AND kind = $2 AND generation = $3
           AND device_generation = $4 AND enrollment_generation = $5
           AND clock_floor <= $7 AND $6::timestamptz - interval '3 minutes' >= enabled_at
           AND EXISTS (SELECT 1 FROM metrics.daemons WHERE device_id = $1 AND expires_at > $7)
           AND EXISTS (SELECT 1 FROM metrics.device_keys WHERE device_id = $1 AND state = 'confirmed')",
    )
    .bind(device)
    .bind(metric.name())
    .bind(generation)
    .bind(source)
    .bind(enrolled)
    .bind(ends_at)
    .bind(now)
    .execute(&mut *conn)
    .await?;
    if written.rows_affected() != 1 {
        return Ok(false);
    }
    prune(conn, &[generation], now).await?;
    Ok(true)
}

async fn window(
    conn: &mut PgConnection,
    generation: Uuid,
    ends_at: DateTime<Utc>,
) -> Result<ThresholdWindow, sqlx::Error> {
    let mut result = ThresholdWindow {
        generation,
        ends_at,
        minute_sums: [None; 3],
        observed_slots: 0,
    };
    let minutes = sqlx::query_as::<_, Minute>(
        "SELECT ((extract(epoch from ($2::timestamptz - endpoint))::bigint / 60))::int AS offset,
                sum(value) AS total, count(*) AS slots
         FROM metrics.threshold_slots WHERE generation = $1 AND endpoint <= $2
             AND endpoint > $2 - interval '3 minutes' GROUP BY 1",
    )
    .bind(generation)
    .bind(ends_at)
    .fetch_all(conn)
    .await?;
    for minute in minutes {
        let offset = usize::try_from(minute.offset).expect("the query bounds the minute offset");
        result.minute_sums[2 - offset] = (minute.slots == 6).then_some(minute.total);
        result.observed_slots += u8::try_from(minute.slots).expect("at most six slots per minute");
    }
    Ok(result)
}
