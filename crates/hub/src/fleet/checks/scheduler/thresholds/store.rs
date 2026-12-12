//! The Checks state is written only under the exact rule row lock.

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use super::{
    RuleTarget,
    decision::{Change, Decision, Mute, Rule},
};
use crate::{fleet::notifications::FixtureDestination, ids::DeviceId};

pub(super) async fn target(
    db: &PgPool,
    (device, rule): (DeviceId, Uuid),
) -> Result<Option<RuleTarget>, sqlx::Error> {
    sqlx::query_as(
        "SELECT id, device_id, kind, source_generation, revision
         FROM checks.threshold_rules WHERE device_id = $1 AND id = $2 AND retired_at IS NULL",
    )
    .bind(device)
    .bind(rule)
    .fetch_optional(db)
    .await
}

#[derive(sqlx::FromRow)]
pub(super) struct Locked {
    pub(super) evaluation_epoch: Uuid,
    threshold_basis_points: i32,
    window_end: Option<DateTime<Utc>>,
    collected_at: Option<DateTime<Utc>>,
    #[sqlx(default)]
    incident: Option<Uuid>,
    mute_epoch: Option<Uuid>,
    mute_until: Option<DateTime<Utc>>,
    current_notice_pending: bool,
    #[sqlx(skip)]
    pub(super) destinations: Vec<FixtureDestination>,
}

impl Locked {
    pub(super) const fn active_incident(&self) -> Option<Uuid> {
        self.incident
    }

    pub(super) fn rule(&self, source: Uuid) -> Rule {
        let mute = self
            .mute_epoch
            .zip(self.mute_until)
            .map(|(epoch, until)| Mute {
                epoch,
                until,
                pending: self.current_notice_pending,
            });
        Rule {
            source,
            minimum: u16::try_from(self.threshold_basis_points)
                .expect("the thresholds table bounds threshold_basis_points"),
            last_window_end: self.window_end,
            last_decided_at: self.collected_at,
            active_incident: self.incident,
            mute,
        }
    }
}

pub(super) async fn lock_exact(
    conn: &mut PgConnection,
    target: &RuleTarget,
) -> Result<Option<Locked>, sqlx::Error> {
    let row = sqlx::query_as::<_, Locked>(
        "SELECT evaluation_epoch, threshold_basis_points, window_end, collected_at,
                mute_epoch, mute_until, current_notice_pending
         FROM checks.threshold_rules
         WHERE id = $1 AND device_id = $2 AND source_generation = $3
            AND revision = $4 AND retired_at IS NULL FOR UPDATE",
    )
    .bind(target.id)
    .bind(target.device_id)
    .bind(target.source_generation)
    .bind(target.revision)
    .fetch_optional(&mut *conn)
    .await?;
    let Some(mut row) = row else {
        return Ok(None);
    };
    // Read the incident in its own statement after taking the rule lock. A joined snapshot
    // taken before waiting could miss the incident opened by the transaction we waited for.
    row.incident = sqlx::query_scalar(
        "SELECT id FROM checks.threshold_incidents
         WHERE rule_id = $1 AND evaluation_epoch = $2 AND closed_at IS NULL",
    )
    .bind(target.id)
    .bind(row.evaluation_epoch)
    .fetch_optional(&mut *conn)
    .await?;
    row.destinations = sqlx::query_as(
        "SELECT channel_id, grant_id FROM checks.threshold_fixture_rule_destinations
         WHERE rule_id = $1 ORDER BY channel_id",
    )
    .bind(target.id)
    .fetch_all(conn)
    .await?;
    Ok(Some(row))
}

pub(super) async fn advance(
    conn: &mut PgConnection,
    rule: Uuid,
    decided: &Decision,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    let consume = matches!(
        decided.change,
        Change::Current { .. } | Change::Recover { .. } | Change::Open { notice: true }
    );
    let opened_while_muted = matches!(decided.change, Change::Open { notice: false });
    sqlx::query(
        "UPDATE checks.threshold_rules
         SET collected_at = $2, window_end = $3, observation = $4,
             current_notice_pending = $8 OR (current_notice_pending AND NOT $5),
             observed_slots = $6, minute_sums = $7
         WHERE id = $1",
    )
    .bind(rule)
    .bind(now)
    .bind(decided.ends_at)
    .bind(decided.evidence.as_str())
    .bind(consume)
    .bind(i16::from(decided.observed_slots))
    .bind(decided.minute_sums.as_slice())
    .bind(opened_while_muted)
    .execute(conn)
    .await?;
    Ok(())
}

pub(super) async fn open_incident(
    conn: &mut PgConnection,
    (rule, epoch): (Uuid, Uuid),
    window_end: DateTime<Utc>,
) -> Result<Uuid, sqlx::Error> {
    sqlx::query_scalar(
        "INSERT INTO checks.threshold_incidents (id, rule_id, evaluation_epoch, opened_window_end)
         VALUES (gen_random_uuid(), $1, $2, $3) RETURNING id",
    )
    .bind(rule)
    .bind(epoch)
    .bind(window_end)
    .fetch_one(conn)
    .await
}

pub(super) async fn close_incident(
    conn: &mut PgConnection,
    incident: Uuid,
    (reason, now): (&str, DateTime<Utc>),
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE checks.threshold_incidents SET closed_at = $2, closure = $3
         WHERE id = $1 AND closed_at IS NULL",
    )
    .bind(incident)
    .bind(now)
    .bind(reason)
    .execute(conn)
    .await?;
    Ok(())
}

pub(super) async fn retire(
    conn: &mut PgConnection,
    rule: Uuid,
    now: DateTime<Utc>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE checks.threshold_rules
         SET retired_at = $2, revision = gen_random_uuid(), observation = 'unknown',
             observed_slots = 0, minute_sums = ARRAY[NULL, NULL, NULL]::bigint[],
             current_notice_pending = false
         WHERE id = $1",
    )
    .bind(rule)
    .bind(now)
    .execute(conn)
    .await?;
    Ok(())
}
