//! Protected rule writes after the caller has revalidated the browser review.

use chrono::{DateTime, TimeDelta, Utc};
use serde::Serialize;
use sqlx::PgConnection;
use uuid::Uuid;

use super::proposal::{Criteria, ExactRule};
use crate::{fleet::notifications::FixtureDestination, ids::DeviceId};

#[derive(Serialize, sqlx::FromRow)]
pub(crate) struct ReviewRule {
    pub(crate) id: Uuid,
    pub(crate) revision: Uuid,
    pub(crate) kind: String,
    pub(crate) threshold_basis_points: i32,
    pub(crate) source_generation: Uuid,
    pub(crate) mute_until: Option<DateTime<Utc>>,
    #[serde(skip)]
    pub(crate) collected_at: Option<DateTime<Utc>>,
    pub(crate) destination_ids: Vec<Uuid>,
}

pub(crate) async fn lock_rule_for_change(
    conn: &mut PgConnection,
    device: DeviceId,
    expected: &ExactRule,
) -> Result<Option<ReviewRule>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, revision, kind, threshold_basis_points, source_generation,
                mute_until, collected_at, destination_ids
         FROM checks.threshold_rules
         WHERE id = $1 AND device_id = $2 AND revision = $3 AND retired_at IS NULL FOR UPDATE",
    )
    .bind(expected.id)
    .bind(device)
    .bind(expected.revision)
    .fetch_optional(conn)
    .await
}

pub(crate) async fn create_rule(
    conn: &mut PgConnection,
    (device, metric, generation): (DeviceId, &str, Uuid),
    criteria: &Criteria,
) -> Result<Option<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as(
        "INSERT INTO checks.threshold_rules
            (id, device_id, kind, threshold_basis_points, source_generation,
             revision, evaluation_epoch, destination_ids)
         VALUES (gen_random_uuid(), $1, $2, $3, $4, gen_random_uuid(), gen_random_uuid(), $5)
         ON CONFLICT (device_id, kind) DO NOTHING RETURNING id, revision",
    )
    .bind(device)
    .bind(metric)
    .bind(criteria.threshold_basis_points)
    .bind(generation)
    .bind(&criteria.destination_ids)
    .fetch_optional(conn)
    .await
}

pub(crate) async fn change_criteria(
    conn: &mut PgConnection,
    target: &ReviewRule,
    criteria: &Criteria,
    (new_generation, now): (Option<Uuid>, DateTime<Utc>),
) -> Result<Option<(Uuid, Uuid)>, sqlx::Error> {
    if (target.threshold_basis_points != criteria.threshold_basis_points)
        != new_generation.is_some()
    {
        return Ok(None);
    }
    if let Some(generation) = new_generation {
        sqlx::query(
            "UPDATE checks.threshold_incidents SET closed_at = $2, closure = 'retired'
             WHERE rule_id = $1 AND closed_at IS NULL",
        )
        .bind(target.id)
        .bind(now)
        .execute(&mut *conn)
        .await?;
        return reset_criteria(conn, target, criteria, generation).await;
    }
    sqlx::query_as(
        "UPDATE checks.threshold_rules SET revision = gen_random_uuid(), destination_ids = $3
         WHERE id = $1 AND revision = $2 RETURNING id, revision",
    )
    .bind(target.id)
    .bind(target.revision)
    .bind(&criteria.destination_ids)
    .fetch_optional(conn)
    .await
}

async fn reset_criteria(
    conn: &mut PgConnection,
    target: &ReviewRule,
    criteria: &Criteria,
    generation: Uuid,
) -> Result<Option<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as(
        "UPDATE checks.threshold_rules SET revision = gen_random_uuid(), evaluation_epoch = gen_random_uuid(),
             threshold_basis_points = $3, destination_ids = $4, source_generation = $5,
             window_end = NULL, observed_slots = 0, minute_sums = ARRAY[NULL, NULL, NULL]::bigint[],
             observation = 'unknown', current_notice_pending = FALSE
         WHERE id = $1 AND revision = $2
         RETURNING id, revision",
    )
    .bind(target.id)
    .bind(target.revision)
    .bind(criteria.threshold_basis_points)
    .bind(&criteria.destination_ids)
    .bind(generation)
    .fetch_optional(conn)
    .await
}

pub(crate) async fn change_mute(
    conn: &mut PgConnection,
    target: &ReviewRule,
    (expiry, now): (Option<DateTime<Utc>>, DateTime<Utc>),
) -> Result<Option<(Uuid, Uuid)>, sqlx::Error> {
    match expiry {
        Some(at) if at > now && at <= now + TimeDelta::hours(24) => {
            set_mute(conn, target, at).await
        }
        None if target.mute_until.is_some_and(|until| until > now) => {
            clear_mute(conn, target, now).await
        }
        _ => Ok(None),
    }
}

async fn set_mute(
    conn: &mut PgConnection,
    target: &ReviewRule,
    expiry: DateTime<Utc>,
) -> Result<Option<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as(
        "UPDATE checks.threshold_rules SET revision = gen_random_uuid(), mute_epoch = gen_random_uuid(),
             mute_until = $3, current_notice_pending = TRUE
         WHERE id = $1 AND revision = $2 RETURNING id, revision",
    )
    .bind(target.id)
    .bind(target.revision)
    .bind(expiry)
    .fetch_optional(conn)
    .await
}

async fn clear_mute(
    conn: &mut PgConnection,
    target: &ReviewRule,
    now: DateTime<Utc>,
) -> Result<Option<(Uuid, Uuid)>, sqlx::Error> {
    sqlx::query_as(
        "UPDATE checks.threshold_rules SET revision = gen_random_uuid(), mute_until = $3,
             current_notice_pending = TRUE
         WHERE id = $1 AND revision = $2 AND mute_until > $3 RETURNING id, revision",
    )
    .bind(target.id)
    .bind(target.revision)
    .bind(now)
    .fetch_optional(conn)
    .await
}

pub(crate) async fn unused_metric(
    conn: &mut PgConnection,
    (device, metric): (DeviceId, &str),
) -> Result<bool, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT NOT EXISTS
            (SELECT 1 FROM checks.threshold_rules WHERE device_id = $1 AND kind = $2)",
    )
    .bind(device)
    .bind(metric)
    .fetch_one(conn)
    .await
}

/// Replace the exact reviewed synthetic grant bindings in the approval transaction.
pub(crate) async fn pin_destinations(
    conn: &mut PgConnection,
    rule: Uuid,
    destinations: &[FixtureDestination],
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM checks.threshold_fixture_rule_destinations WHERE rule_id = $1")
        .bind(rule)
        .execute(&mut *conn)
        .await?;
    let (channels, grants): (Vec<_>, Vec<_>) = destinations
        .iter()
        .map(|destination| (destination.channel_id, destination.grant_id))
        .unzip();
    sqlx::query(
        "INSERT INTO checks.threshold_fixture_rule_destinations (rule_id, channel_id, grant_id)
         SELECT $1, channel, grant_id FROM unnest($2::uuid[], $3::uuid[]) AS pinned(channel, grant_id)",
    )
    .bind(rule)
    .bind(channels)
    .bind(grants)
    .execute(conn)
    .await?;
    Ok(())
}
