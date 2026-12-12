//! An explicitly seeded disposable profile precedes, and never infers, rule eligibility.

mod collection;

pub(crate) use collection::start_collection;

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use super::current_generations;
use crate::{
    fleet::{devices, metrics::Error},
    ids::DeviceId,
};

#[derive(sqlx::FromRow)]
pub(crate) struct FixtureProfile {
    pub(crate) generation: Uuid,
    pub(crate) device_id: DeviceId,
    pub(crate) token_expires: DateTime<Utc>,
}

pub(crate) async fn lock_fixture_profile(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Option<FixtureProfile>, Error> {
    if !cfg!(any(test, feature = "test-support")) {
        return Ok(None);
    }
    match devices::lock_metrics_source(conn, device).await {
        Ok(devices::MetricsSource::Daemon) => {}
        Ok(_) | Err(devices::Error::NotFound(_)) => return Ok(None),
        Err(devices::Error::Database(database)) => return Err(Error::Database(database)),
        Err(_) => return Err(Error::Unreadable),
    }
    let Some((source, enrollment)) = current_generations(conn, device).await? else {
        return Ok(None);
    };
    let row = sqlx::query_as(
        "SELECT profile.generation, profile.device_id,
                d.expires_at AS token_expires
         FROM metrics.threshold_fixture_profiles AS profile
         JOIN metrics.daemons AS d ON d.device_id = profile.device_id
         WHERE profile.device_id = $1 AND profile.device_generation = $2
           AND profile.enrollment_generation = $3
           AND EXISTS (SELECT 1 FROM metrics.device_keys WHERE device_id = $1 AND state = 'confirmed')
         FOR UPDATE OF profile",
    )
    .bind(device)
    .bind(source)
    .bind(enrollment)
    .fetch_optional(conn)
    .await?;
    Ok(row)
}

/// Whether the rule's exact collection was explicitly activated for the held profile.
pub(crate) async fn source_uses_fixture_profile(
    conn: &mut PgConnection,
    profile: &FixtureProfile,
    generation: Uuid,
) -> Result<bool, Error> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (
            SELECT 1 FROM metrics.threshold_sources AS s
            JOIN metrics.threshold_fixture_profiles AS p ON p.generation = s.fixture_profile_generation
            WHERE s.device_id = $1 AND p.generation = $2 AND s.generation = $3
              AND s.device_id = p.device_id AND s.device_generation = p.device_generation
              AND s.enrollment_generation = p.enrollment_generation
        )",
    )
    .bind(profile.device_id)
    .bind(profile.generation)
    .bind(generation)
    .fetch_one(conn)
    .await?)
}
