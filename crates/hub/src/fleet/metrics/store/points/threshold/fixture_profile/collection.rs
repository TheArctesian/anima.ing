//! Start a fresh collection under the same current locked profile and monotonic floor.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::super::ThresholdMetric;
use super::FixtureProfile;
use crate::fleet::metrics::Error;

/// Replace an exact metric's collection era after protected approval, under the held profile and
/// enrollment locks. No old sample is adopted by the new decision.
pub(crate) async fn start_collection(
    conn: &mut PgConnection,
    metric: ThresholdMetric,
    profile: &FixtureProfile,
    now: DateTime<Utc>,
) -> Result<Option<Uuid>, Error> {
    if now >= profile.token_expires {
        return Ok(None);
    }
    let device = profile.device_id;
    let floor: Option<DateTime<Utc>> = sqlx::query_scalar(
        "SELECT clock_floor FROM metrics.threshold_sources
         WHERE device_id = $1 AND kind = $2 FOR UPDATE",
    )
    .bind(device)
    .bind(metric.name())
    .fetch_optional(&mut *conn)
    .await?;
    if floor.is_some_and(|floor| floor > now) {
        return Ok(None);
    }
    sqlx::query("DELETE FROM metrics.threshold_sources WHERE device_id = $1 AND kind = $2")
        .bind(device)
        .bind(metric.name())
        .execute(&mut *conn)
        .await?;
    let generation = sqlx::query_scalar(
        "INSERT INTO metrics.threshold_sources
            (device_id, kind, generation, device_generation, enrollment_generation, profile,
             fixture_profile_generation, enabled_at, clock_floor)
         SELECT device_id, $2, gen_random_uuid(), device_generation, enrollment_generation,
                'disposable', generation, $4, $4
         FROM metrics.threshold_fixture_profiles WHERE device_id = $1 AND generation = $3
         RETURNING generation",
    )
    .bind(device)
    .bind(metric.name())
    .bind(profile.generation)
    .bind(now)
    .fetch_one(conn)
    .await?;
    Ok(Some(generation))
}
