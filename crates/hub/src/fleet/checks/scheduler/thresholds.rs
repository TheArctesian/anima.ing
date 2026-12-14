//! Dedicated fixture-only device threshold rules. Generic checks have no route to this state.

pub(crate) mod approved;
mod decision;
pub(crate) mod projection;
pub(crate) mod proposal;
pub(crate) mod requests;
mod store;

use chrono::{DateTime, Utc};
use sqlx::{PgConnection, PgPool};
use uuid::Uuid;

use self::decision::{Change, Window};
use crate::{
    clock::Clock,
    fleet::notifications::{Notice, ThresholdFixtureIntent, enqueue_threshold_fixture},
    ids::DeviceId,
};

/// The exact immutable inputs the wiring must use when reading sealed Metrics evidence.
#[derive(sqlx::FromRow)]
pub struct RuleTarget {
    pub id: Uuid,
    pub device_id: DeviceId,
    pub kind: String,
    pub source_generation: Uuid,
    pub revision: Uuid,
}

/// An exact rule can be selected for evaluation by the disposable Hub wiring.
///
/// # Errors
/// The database failed to read the rule.
pub async fn target_for_fixture(
    db: &PgPool,
    scope: (DeviceId, Uuid),
) -> Result<Option<RuleTarget>, sqlx::Error> {
    if !cfg!(any(test, feature = "test-support")) {
        return Ok(None);
    }
    store::target(db, scope).await
}

/// Applies evidence while the caller still holds the Metrics generation lock.
///
/// # Errors
/// The database failed to commit an exact decision or synthetic intent.
pub async fn decide_for_fixture(
    conn: &mut PgConnection,
    target: &RuleTarget,
    (generation, ends_at, minute_sums, observed_slots): (Uuid, DateTime<Utc>, [Option<i64>; 3], u8),
    clock: &dyn Clock,
) -> Result<Option<DateTime<Utc>>, sqlx::Error> {
    if !cfg!(any(test, feature = "test-support")) {
        return Ok(None);
    }
    let Some(locked) = store::lock_exact(conn, target).await? else {
        return Ok(None);
    };
    let now = clock.now();
    let window = Window {
        generation,
        ends_at,
        minute_sums,
        observed_slots,
    };
    let Some(decided) = locked.rule(target.source_generation).decide(&window, now) else {
        return Ok(None);
    };
    let notice = apply_incident(conn, (target.id, locked.evaluation_epoch), &decided, now).await?;
    store::advance(conn, target.id, &decided, now).await?;
    if let Some((incident, notice)) = notice {
        enqueue_threshold_fixture(
            conn,
            ThresholdFixtureIntent {
                rule: target.id,
                revision: target.revision,
                evaluation_epoch: locked.evaluation_epoch,
                source_generation: target.source_generation,
                incident,
                notice,
                window_end: decided.ends_at,
                decided_at: now,
                destinations: &locked.destinations,
            },
        )
        .await?;
    }
    Ok(Some(now))
}

/// Retires an exact rule whose source no longer has authority. This never records recovery.
///
/// # Errors
/// The database failed to retire the exact rule or close its incident.
pub async fn retire_fixture_rule(
    conn: &mut PgConnection,
    target: &RuleTarget,
    clock: &dyn Clock,
) -> Result<bool, sqlx::Error> {
    if !cfg!(any(test, feature = "test-support")) {
        return Ok(false);
    }
    let Some(row) = store::lock_exact(conn, target).await? else {
        return Ok(false);
    };
    let now = clock.now();
    if let Some(incident) = row.active_incident() {
        store::close_incident(conn, incident, ("retired", now)).await?;
    }
    store::retire(conn, target.id, now).await?;
    Ok(true)
}

async fn apply_incident(
    conn: &mut PgConnection,
    scope: (Uuid, Uuid),
    decided: &decision::Decision,
    now: DateTime<Utc>,
) -> Result<Option<(Uuid, Notice)>, sqlx::Error> {
    let notice = match decided.change {
        Change::Hold => None,
        Change::Open { notice } => {
            let incident = store::open_incident(conn, scope, decided.ends_at).await?;
            notice.then_some((incident, Notice::Opened))
        }
        Change::Current { incident, mute } => Some((incident, Notice::Current(mute))),
        Change::Recover { incident, notice } => {
            store::close_incident(conn, incident, ("recovery", now)).await?;
            notice.then_some((incident, Notice::Recovery))
        }
    };
    Ok(notice)
}
