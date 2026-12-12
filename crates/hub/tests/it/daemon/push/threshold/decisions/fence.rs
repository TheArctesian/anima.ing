//! A PostgreSQL decision must remain the same eligible window through commit.

use std::sync::atomic::{AtomicU8, Ordering};

use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    Clock, Daemons, PVE_01, configured, configured_rule, device, evaluate_threshold_fixture, feed,
    intents, mute, pushing_now,
};

struct CommitClock {
    cutoff: AtomicU8,
    sealed: DateTime<Utc>,
    decided: DateTime<Utc>,
    final_at: DateTime<Utc>,
}

impl Clock for CommitClock {
    fn now(&self) -> DateTime<Utc> {
        match self.cutoff.fetch_add(1, Ordering::Relaxed) {
            0 => self.sealed,
            1 => self.decided,
            _ => self.final_at,
        }
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_decision_does_not_commit_after_await_crosses_its_age(pool: PgPool) {
    let start = pushing_now(&pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let daemons = Daemons::at(&pool, start).await;
    let token = daemons.token_for(PVE_01).await;
    let generation = configured(&pool, start).await;
    let (rule, _) = configured_rule(&pool, generation).await;
    feed(&daemons, &token, start, (1..=18, 75.0)).await;
    let clock = CommitClock {
        cutoff: AtomicU8::new(0),
        sealed: start + TimeDelta::seconds(200),
        decided: start + TimeDelta::seconds(200),
        final_at: start + TimeDelta::minutes(5),
    };
    assert!(
        !evaluate_threshold_fixture(&pool, (device(), rule), &clock)
            .await
            .unwrap()
    );
    assert!(clock.cutoff.load(Ordering::Relaxed) >= 3);
    assert_eq!(intents(&pool, rule, "opened").await, 0);
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM checks.threshold_incidents WHERE rule_id = $1"
        )
        .bind(rule)
        .fetch_one(&pool)
        .await
        .unwrap(),
        0
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_decision_does_not_commit_when_enrollment_expires_after_seal(pool: PgPool) {
    let start = pushing_now(&pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let daemons = Daemons::at(&pool, start).await;
    let token = daemons.token_for(PVE_01).await;
    let generation = configured(&pool, start).await;
    let (rule, _) = configured_rule(&pool, generation).await;
    feed(&daemons, &token, start, (1..=18, 75.0)).await;
    let late = start + TimeDelta::seconds(201);
    sqlx::query("UPDATE metrics.daemons SET expires_at = $2 WHERE device_id = $1")
        .bind(device())
        .bind(late)
        .execute(&pool)
        .await
        .unwrap();
    let clock = CommitClock {
        cutoff: AtomicU8::new(0),
        sealed: late - TimeDelta::seconds(1),
        decided: late - TimeDelta::seconds(1),
        final_at: late,
    };
    assert!(
        !evaluate_threshold_fixture(&pool, (device(), rule), &clock)
            .await
            .unwrap()
    );
    assert!(clock.cutoff.load(Ordering::Relaxed) >= 3);
    assert_eq!(intents(&pool, rule, "opened").await, 0);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_decision_does_not_commit_a_superseded_window_even_while_fresh(pool: PgPool) {
    assert_late_decision_refused(&pool, (200, 200, 260), None).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_decision_does_not_commit_across_a_clock_rewind_into_mute(pool: PgPool) {
    // The final time remains above the Metrics seal clock but precedes the decision's clock.
    assert_late_decision_refused(&pool, (220, 231, 228), Some(230)).await;
}

async fn assert_late_decision_refused(
    pool: &PgPool,
    (sealed, decided, final_at): (i64, i64, i64),
    mute_until: Option<i64>,
) {
    let start = pushing_now(pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let daemons = Daemons::at(pool, start).await;
    let token = daemons.token_for(PVE_01).await;
    let generation = configured(pool, start).await;
    let (rule, _) = configured_rule(pool, generation).await;
    feed(&daemons, &token, start, (1..=18, 75.0)).await;
    if let Some(seconds) = mute_until {
        mute(pool, rule, start + TimeDelta::seconds(seconds)).await;
    }
    let clock = CommitClock {
        cutoff: AtomicU8::new(0),
        sealed: start + TimeDelta::seconds(sealed),
        decided: start + TimeDelta::seconds(decided),
        final_at: start + TimeDelta::seconds(final_at),
    };
    assert!(
        !evaluate_threshold_fixture(pool, (device(), rule), &clock)
            .await
            .unwrap()
    );
    assert!(clock.cutoff.load(Ordering::Relaxed) >= 3);
    assert_eq!(intents(pool, rule, "opened").await, 0);
    assert!(!decision_recorded(pool, rule).await);
}

async fn decision_recorded(pool: &PgPool, rule: Uuid) -> bool {
    sqlx::query_scalar("SELECT collected_at IS NOT NULL FROM checks.threshold_rules WHERE id = $1")
        .bind(rule)
        .fetch_one(pool)
        .await
        .unwrap()
}
