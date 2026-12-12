//! Stores disposable threshold intents separately from every table the sender reads.

use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

#[derive(Clone, Copy)]
pub(crate) enum Notice {
    Opened,
    Current(Uuid),
    Recovery,
}

impl Notice {
    const fn parts(self) -> (&'static str, Option<Uuid>) {
        match self {
            Self::Opened => ("opened", None),
            Self::Current(epoch) => ("current", Some(epoch)),
            Self::Recovery => ("recovery", None),
        }
    }
}

pub(crate) struct ThresholdFixtureIntent<'a> {
    pub(crate) rule: Uuid,
    pub(crate) revision: Uuid,
    pub(crate) evaluation_epoch: Uuid,
    pub(crate) source_generation: Uuid,
    pub(crate) incident: Uuid,
    pub(crate) notice: Notice,
    pub(crate) window_end: DateTime<Utc>,
    pub(crate) decided_at: DateTime<Utc>,
    pub(crate) destination_ids: &'a [Uuid],
}

pub(crate) async fn enqueue_threshold_fixture(
    conn: &mut PgConnection,
    event: ThresholdFixtureIntent<'_>,
) -> Result<(), sqlx::Error> {
    if !cfg!(any(test, feature = "test-support")) {
        return Ok(());
    }
    let (kind, mute) = event.notice.parts();
    sqlx::query(
        "WITH eligible AS (
            SELECT destination.channel_id, destination.grant_id
            FROM notifications.threshold_fixture_destinations AS destination
            WHERE destination.channel_id = ANY($1)
              AND ($7 <> 'recovery' OR EXISTS (
                SELECT 1 FROM notifications.threshold_fixture_intents AS prior
                WHERE prior.rule_id = $2 AND prior.evaluation_epoch = $3 AND prior.incident_id = $6
                  AND prior.channel_id = destination.channel_id
                  AND prior.destination_grant = destination.grant_id
                  AND prior.kind <> 'recovery' AND prior.fixture_observed_at IS NOT NULL
              ))
            ORDER BY destination.channel_id FOR SHARE OF destination
         )
         INSERT INTO notifications.threshold_fixture_intents
             (id, channel_id, destination_grant, rule_id, evaluation_epoch, rule_revision,
              source_generation, incident_id, kind, mute_epoch, window_end, decided_at)
         SELECT gen_random_uuid(), eligible.channel_id, eligible.grant_id, $2, $3, $4,
                $5, $6, $7, $8, $9, $10
         FROM eligible ON CONFLICT DO NOTHING",
    )
    .bind(event.destination_ids)
    .bind(event.rule)
    .bind(event.evaluation_epoch)
    .bind(event.revision)
    .bind(event.source_generation)
    .bind(event.incident)
    .bind(kind)
    .bind(mute)
    .bind(event.window_end)
    .bind(event.decided_at)
    .execute(conn)
    .await?;
    Ok(())
}
