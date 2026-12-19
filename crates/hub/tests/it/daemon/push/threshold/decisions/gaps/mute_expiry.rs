//! An incident that opens during a mute gets one current notice, and only on fresh evidence.

use chrono::TimeDelta;
use sqlx::PgPool;

use super::{Fixture, assert_nothing_sent, current_notice_epochs};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h188_threshold_current_notice_after_a_mute_waits_for_fresh_complete_evidence(
    pool: PgPool,
) {
    let alert = Fixture::new(&pool).await;
    let epoch = alert.mute_until(&pool, 5).await;
    alert.minutes(1..=2, 80.0).await;
    for minute in 3..=5 {
        // The round after minute 5 is after the expiry, but its last minute began before it.
        alert.minutes(minute..=minute, 80.0).await;
        assert!(alert.decide(&pool, (minute, 20)).await);
    }
    assert_eq!(alert.incidents(&pool).await, vec![None]);
    // A gap after the expiry, then a mixed window: the incident stays and no notice is due.
    assert!(alert.decide(&pool, (6, 20)).await);
    alert.minutes(7..=7, 40.0).await;
    alert.minutes(8..=9, 80.0).await;
    assert!(alert.decide(&pool, (9, 20)).await);
    assert_eq!(alert.last_decision(&pool).await.0, "mixed");
    assert_eq!(alert.intents(&pool, "current").await, 0);

    alert.minutes(10..=10, 80.0).await;
    assert!(alert.decide(&pool, (10, 20)).await);
    assert_eq!(current_notice_epochs(&pool, alert.rule).await, vec![epoch]);
    alert.minutes(11..=11, 80.0).await;
    assert!(alert.decide(&pool, (11, 20)).await);
    assert_eq!(alert.intents(&pool, "current").await, 2);
    // No notice of the opening inside the mute is ever released.
    assert_eq!(alert.intents(&pool, "opened").await, 0);
    assert_nothing_sent(&pool).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h188_threshold_incident_opened_after_a_mute_expired_gets_no_current_notice(pool: PgPool) {
    let alert = Fixture::new(&pool).await;
    alert.mute_until(&pool, 2).await;
    alert.minutes(1..=3, 80.0).await;
    assert!(alert.decide(&pool, (3, 20)).await);
    assert_eq!(alert.intents(&pool, "opened").await, 2);
    alert.minutes(4..=4, 80.0).await;
    assert!(alert.decide(&pool, (4, 20)).await);
    assert_eq!(alert.intents(&pool, "current").await, 0);
    assert_nothing_sent(&pool).await;
}

/// Reproduces finding F5 of the H188 record and pins option A of OD-HOST-120: each minute of the
/// window is inside the mute, but the first round after the expiry writes the opened intents.
/// Task T5 of the record changes this test if the operator chooses option B.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h188_threshold_window_that_ends_at_the_mute_expiry_opens_with_its_notice(pool: PgPool) {
    let alert = Fixture::new(&pool).await;
    alert.mute_until(&pool, 3).await;
    alert.minutes(1..=3, 80.0).await;
    assert!(alert.decide(&pool, (3, 20)).await);
    assert_eq!(alert.incidents(&pool).await, vec![None]);
    assert_eq!(alert.intents(&pool, "opened").await, 2);
    assert_eq!(alert.intents(&pool, "current").await, 0);
    assert_nothing_sent(&pool).await;
}

/// Reproduces finding F6 of the H188 record: the mute ends by the Hub wall clock. When the Hub
/// and the device share a clock that steps forward, the stepped summaries are fresh evidence
/// after the expiry. Change this test when the clock review gives the mute a monotonic bound.
#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h188_threshold_forward_clock_step_ends_a_mute_early_and_a_step_back_blanks_evidence(
    pool: PgPool,
) {
    let alert = Fixture::new(&pool).await;
    alert.mute_until(&pool, 30).await;
    alert.minutes(1..=3, 80.0).await;
    assert!(alert.decide(&pool, (3, 20)).await);
    assert_eq!(alert.intents(&pool, "opened").await, 0);

    // The shared clock steps forward 30 minutes, past the expiry, 30 seconds into minute 4.
    alert.move_to(3, 30);
    alert.hub.clock.advance(TimeDelta::minutes(30));
    alert.minutes(35..=37, 80.0).await;
    assert!(alert.decide(&pool, (37, 20)).await);
    assert_eq!(alert.intents(&pool, "current").await, 2);
    let stepped = alert.now();

    // The clock steps back to the true time, early in minute 8. Until it passes the stepped
    // time again, the Hub admits no summary and makes no decision.
    alert.hub.clock.advance(TimeDelta::minutes(-30));
    alert.minutes(8..=10, 40.0).await;
    assert!(!alert.decide(&pool, (10, 20)).await);
    assert_eq!(alert.incidents(&pool).await, vec![None]);
    assert_eq!(
        alert.last_decision(&pool).await,
        ("above".to_owned(), Some(stepped))
    );
    assert_nothing_sent(&pool).await;
}
