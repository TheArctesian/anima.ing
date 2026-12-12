//! Rechecks the Metrics evidence immediately before the caller commits a decision.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::{ThresholdMetric, ThresholdWindow, current_generations, newest_seal_ready_end};
use crate::{
    clock::Clock,
    fleet::{devices, metrics::Error},
    ids::DeviceId,
};

/// Rechecks exact-generation identity, rollback and age in the still-locked transaction.
///
/// # Errors
/// The current device or its enrolled source could not be read.
pub async fn threshold_fixture_decision_is_current(
    conn: &mut PgConnection,
    scope: (DeviceId, ThresholdMetric),
    (window, decided_at): (&ThresholdWindow, DateTime<Utc>),
    clock: &dyn Clock,
) -> Result<bool, Error> {
    let Some((expires_at, clock_floor)) =
        current(conn, scope, window.generation, Some(window.ends_at)).await?
    else {
        return Ok(false);
    };
    // Capture time after the last awaited database read. The caller commits once we return.
    let now = clock.now();
    Ok(now >= clock_floor
        && now >= decided_at
        && now < expires_at
        && now < window.ends_at + TimeDelta::minutes(2)
        && newest_seal_ready_end(now) == Some(window.ends_at))
}

/// Whether the exact scope no longer belongs to a current daemon enrollment.
///
/// # Errors
/// The current device or its enrolled source could not be read.
pub async fn threshold_fixture_scope_retired(
    conn: &mut PgConnection,
    scope: (DeviceId, ThresholdMetric),
    generation: Uuid,
) -> Result<bool, Error> {
    if !cfg!(any(test, feature = "test-support")) {
        return Ok(false);
    }
    Ok(current(conn, scope, generation, None).await?.is_none())
}

async fn current(
    conn: &mut PgConnection,
    (device, metric): (DeviceId, ThresholdMetric),
    generation: Uuid,
    sealed_through: Option<DateTime<Utc>>,
) -> Result<Option<(DateTime<Utc>, DateTime<Utc>)>, Error> {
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
    let row = sqlx::query_as(
        "SELECT daemon.expires_at, s.clock_floor
         FROM metrics.threshold_sources AS s JOIN metrics.daemons AS daemon ON daemon.device_id = s.device_id
         WHERE s.device_id = $1 AND s.kind = $2 AND s.generation = $3
           AND s.device_generation = $4 AND s.enrollment_generation = $5
           AND ($6::timestamptz IS NULL OR s.sealed_through >= $6)
           AND EXISTS (SELECT 1 FROM metrics.device_keys WHERE device_id = $1 AND state = 'confirmed')
         FOR UPDATE OF s",
    )
    .bind(device)
    .bind(metric.name())
    .bind(generation)
    .bind(source)
    .bind(enrolled)
    .bind(sealed_through)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}
