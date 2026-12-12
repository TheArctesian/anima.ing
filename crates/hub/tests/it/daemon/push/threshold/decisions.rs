//! PostgreSQL integration of the sealed K8 window and the isolated threshold decision store.

use std::sync::atomic::{AtomicU8, Ordering};

use anima_hub::{clock::Clock, schema::evaluate_threshold_fixture};
use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use super::{Daemons, PVE_01, configured, device, push, pushing_now};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_decision_serializes_duplicate_rounds_and_sends_nothing(pool: PgPool) {
    let start = pushing_now(&pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let daemons = Daemons::at(&pool, start).await;
    let token = daemons.token_for(PVE_01).await;
    let generation = configured(&pool, start).await;
    let (rule, destinations) = configured_rule(&pool, generation).await;
    let scope = (device(), rule);
    feed(&daemons, &token, start, (1..=18, 75.0)).await;
    daemons.clock.advance(TimeDelta::seconds(20));
    let (first, concurrent) = tokio::join!(
        evaluate_threshold_fixture(&pool, scope, daemons.clock.as_ref()),
        evaluate_threshold_fixture(&pool, scope, daemons.clock.as_ref()),
    );
    assert_ne!(first.unwrap(), concurrent.unwrap());
    assert_eq!(intents(&pool, rule, "opened").await, 2);

    // Only one destination actually observed an active fixture intent.
    sqlx::query(
        "UPDATE notifications.threshold_fixture_intents SET fixture_observed_at = $3
         WHERE rule_id = $1 AND channel_id = $2",
    )
    .bind(rule)
    .bind(destinations[0])
    .bind(daemons.clock.now())
    .execute(&pool)
    .await
    .unwrap();

    let original = mute(&pool, rule, start + TimeDelta::seconds(210)).await;
    let replacement = mute(&pool, rule, start + TimeDelta::seconds(220)).await;
    assert_ne!(original, replacement);
    feed(&daemons, &token, start, (19..=24, 75.0)).await;
    daemons.clock.advance(TimeDelta::seconds(20));
    assert!(
        evaluate_threshold_fixture(&pool, scope, daemons.clock.as_ref())
            .await
            .unwrap()
    );
    assert_eq!(intents(&pool, rule, "current").await, 0);

    feed(&daemons, &token, start, (25..=30, 75.0)).await;
    daemons.clock.advance(TimeDelta::seconds(20));
    assert!(
        evaluate_threshold_fixture(&pool, scope, daemons.clock.as_ref())
            .await
            .unwrap()
    );
    assert!(
        !evaluate_threshold_fixture(&pool, scope, daemons.clock.as_ref())
            .await
            .unwrap()
    );
    assert_eq!(current_notice_epochs(&pool, rule).await, vec![replacement]);

    feed(&daemons, &token, start, (31..=48, 70.0)).await;
    daemons.clock.advance(TimeDelta::seconds(20));
    assert!(
        evaluate_threshold_fixture(&pool, scope, daemons.clock.as_ref())
            .await
            .unwrap()
    );
    assert_eq!(intents(&pool, rule, "recovery").await, 1);
    assert_closed_cleanly(&pool, rule).await;
}

async fn assert_closed_cleanly(pool: &PgPool, rule: Uuid) {
    assert_eq!(
        sqlx::query_scalar::<_, Option<String>>(
            "SELECT closure FROM checks.threshold_incidents WHERE rule_id = $1",
        )
        .bind(rule)
        .fetch_one(pool)
        .await
        .unwrap()
        .as_deref(),
        Some("recovery")
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM notifications.outbox")
            .fetch_one(pool)
            .await
            .unwrap(),
        0
    );
}

struct LateCommitClock {
    cutoff: AtomicU8,
    observed: DateTime<Utc>,
    late: DateTime<Utc>,
}

impl Clock for LateCommitClock {
    fn now(&self) -> DateTime<Utc> {
        if self.cutoff.fetch_add(1, Ordering::Relaxed) < 2 {
            self.observed
        } else {
            self.late
        }
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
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
    let clock = LateCommitClock {
        cutoff: AtomicU8::new(0),
        observed: start + TimeDelta::seconds(200),
        late: start + TimeDelta::minutes(5),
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
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_decision_retires_replaced_sources_without_a_recovery(pool: PgPool) {
    let start = pushing_now(&pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let daemons = Daemons::at(&pool, start).await;
    let token = daemons.token_for(PVE_01).await;
    let generation = configured(&pool, start).await;
    let (rule, _) = configured_rule(&pool, generation).await;
    feed(&daemons, &token, start, (1..=18, 75.0)).await;
    daemons.clock.advance(TimeDelta::seconds(20));
    let scope = (device(), rule);
    assert!(
        evaluate_threshold_fixture(&pool, scope, daemons.clock.as_ref())
            .await
            .unwrap()
    );
    sqlx::query("UPDATE devices.devices SET metrics_source = 'none' WHERE id = $1")
        .bind(device())
        .execute(&pool)
        .await
        .unwrap();
    daemons.clock.advance(TimeDelta::seconds(10));
    assert!(
        evaluate_threshold_fixture(&pool, scope, daemons.clock.as_ref())
            .await
            .unwrap()
    );
    let closure: String =
        sqlx::query_scalar("SELECT closure FROM checks.threshold_incidents WHERE rule_id = $1")
            .bind(rule)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(closure, "retired");
    assert_eq!(intents(&pool, rule, "recovery").await, 0);
    assert!(
        !evaluate_threshold_fixture(&pool, scope, daemons.clock.as_ref())
            .await
            .unwrap()
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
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
    let clock = LateCommitClock {
        cutoff: AtomicU8::new(0),
        observed: late - TimeDelta::seconds(1),
        late,
    };
    assert!(
        !evaluate_threshold_fixture(&pool, (device(), rule), &clock)
            .await
            .unwrap()
    );
    assert!(clock.cutoff.load(Ordering::Relaxed) >= 3);
    assert_eq!(intents(&pool, rule, "opened").await, 0);
}

async fn feed(
    daemons: &Daemons,
    token: &str,
    start: DateTime<Utc>,
    (slots, percent): (std::ops::RangeInclusive<i64>, f64),
) {
    for slot in slots {
        let at = start + TimeDelta::seconds(slot * 10);
        let now = daemons.clock.now();
        if at > now {
            daemons.clock.advance(at - now);
        }
        push(daemons, token, at, percent).await;
    }
}

async fn configured_rule(pool: &PgPool, generation: Uuid) -> (Uuid, [Uuid; 3]) {
    let rule = Uuid::new_v4();
    let destinations = [Uuid::new_v4(), Uuid::new_v4(), Uuid::new_v4()];
    for (index, dest) in destinations.iter().enumerate() {
        sqlx::query(
            "INSERT INTO notifications.channels (id, name, kind) VALUES ($1, $2, 'webhook')",
        )
        .bind(dest)
        .bind(format!("Disposable channel {index}"))
        .execute(pool)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO notifications.threshold_fixture_destinations (channel_id, grant_id)
         SELECT dest, gen_random_uuid() FROM unnest($1::uuid[]) AS dest",
    )
    .bind(&destinations[..2])
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO checks.threshold_rules
            (id, device_id, kind, threshold_basis_points, source_generation,
             revision, evaluation_epoch, destination_ids)
         VALUES ($1, $2, 'cpu_percent', 7500, $3, gen_random_uuid(), gen_random_uuid(), $4)",
    )
    .bind(rule)
    .bind(device())
    .bind(generation)
    .bind(&destinations[..])
    .execute(pool)
    .await
    .unwrap();
    (rule, destinations)
}

async fn mute(pool: &PgPool, rule: Uuid, until: DateTime<Utc>) -> Uuid {
    sqlx::query_scalar(
        "UPDATE checks.threshold_rules
         SET revision = gen_random_uuid(), mute_epoch = gen_random_uuid(), mute_until = $2,
             current_notice_pending = TRUE
         WHERE id = $1 RETURNING mute_epoch",
    )
    .bind(rule)
    .bind(until)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn current_notice_epochs(pool: &PgPool, rule: Uuid) -> Vec<Uuid> {
    let mut rows: Vec<Uuid> = sqlx::query_scalar(
        "SELECT mute_epoch FROM notifications.threshold_fixture_intents WHERE rule_id = $1 AND kind = 'current'",
    )
    .bind(rule)
    .fetch_all(pool)
    .await
    .unwrap();
    assert_eq!(rows.len(), 2);
    rows.dedup();
    rows
}

async fn intents(pool: &PgPool, rule: Uuid, kind: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM notifications.threshold_fixture_intents WHERE rule_id = $1 AND kind = $2")
        .bind(rule)
        .bind(kind)
        .fetch_one(pool)
        .await
        .unwrap()
}
