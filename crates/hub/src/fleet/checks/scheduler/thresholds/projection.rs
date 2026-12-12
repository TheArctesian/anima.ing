//! The capped stored status of one exact device. Reading it never evaluates evidence.

use chrono::{DateTime, TimeDelta, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ids::DeviceId;

#[derive(sqlx::FromRow)]
pub(crate) struct RuleStatus {
    pub(crate) id: Uuid,
    pub(crate) revision: Uuid,
    pub(crate) source_generation: Uuid,
    pub(crate) kind: String,
    pub(crate) threshold_basis_points: i32,
    pub(crate) window_end: Option<DateTime<Utc>>,
    pub(crate) collected_at: Option<DateTime<Utc>>,
    pub(crate) observation: String,
    pub(crate) observed_slots: i16,
    pub(crate) minute_sums: Vec<Option<i64>>,
    pub(crate) incident_id: Option<Uuid>,
    pub(crate) opened_window_end: Option<DateTime<Utc>>,
    pub(crate) mute_until: Option<DateTime<Utc>>,
}

impl RuleStatus {
    /// An old sample can preserve the incident, but cannot supply a current measurement.
    pub(crate) fn evidence_is_current(&self, now: DateTime<Utc>) -> bool {
        self.window_end
            .is_some_and(|end| now < end + TimeDelta::minutes(2))
            && self.collected_at.is_some_and(|recorded| recorded <= now)
    }
}

pub(crate) async fn exact_rule_status(
    conn: &mut PgConnection,
    device: DeviceId,
) -> Result<Vec<RuleStatus>, sqlx::Error> {
    sqlx::query_as(
        "SELECT r.id, r.revision, r.source_generation, r.kind, r.threshold_basis_points, r.window_end, r.collected_at,
                r.observation, r.observed_slots, r.minute_sums, r.mute_until,
                i.id AS incident_id, i.opened_window_end
         FROM checks.threshold_rules AS r
         LEFT JOIN checks.threshold_incidents AS i
           ON i.rule_id = r.id AND i.evaluation_epoch = r.evaluation_epoch AND i.closed_at IS NULL
         WHERE r.device_id = $1 AND r.retired_at IS NULL ORDER BY r.kind LIMIT 2",
    )
    .bind(device)
    .fetch_all(conn)
    .await
}
