//! A recovery needs three fresh complete minutes, respects the mute and happens once.

use sqlx::PgPool;

use super::{Fixture, assert_nothing_sent, device, evaluate_threshold_fixture};

fn closed(closures: &[&str]) -> Vec<Option<String>> {
    closures
        .iter()
        .map(|closure| Some((*closure).to_owned()))
        .collect()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h188_threshold_recovery_after_a_gap_needs_three_fresh_complete_minutes(pool: PgPool) {
    let alert = Fixture::new(&pool).await;
    alert.minutes(1..=3, 80.0).await;
    assert!(alert.decide(&pool, (3, 20)).await);
    alert.observe(&pool, 0).await;
    // Minutes 4 and 5 have no summary, and minute 6 has only its last three endpoints.
    for minute in 4..=5 {
        assert!(alert.decide(&pool, (minute, 20)).await);
    }
    alert.slots(34..=36, 40.0).await;
    assert!(alert.decide(&pool, (6, 20)).await);
    for minute in 7..=8 {
        alert.minutes(minute..=minute, 40.0).await;
        assert!(alert.decide(&pool, (minute, 20)).await);
        assert_eq!(alert.last_decision(&pool).await.0, "unknown");
    }
    assert_eq!(alert.incidents(&pool).await, vec![None]);
    assert_eq!(alert.intents(&pool, "recovery").await, 0);

    alert.minutes(9..=9, 40.0).await;
    assert!(alert.decide(&pool, (9, 20)).await);
    assert_eq!(alert.incidents(&pool).await, closed(&["recovery"]));
    assert_eq!(alert.intents(&pool, "recovery").await, 1);
    assert_nothing_sent(&pool).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h188_threshold_recovery_inside_a_mute_releases_nothing_after_the_expiry(pool: PgPool) {
    let alert = Fixture::new(&pool).await;
    alert.minutes(1..=3, 80.0).await;
    assert!(alert.decide(&pool, (3, 20)).await);
    alert.observe(&pool, 0).await;
    alert.mute_until(&pool, 8).await;
    alert.minutes(4..=6, 40.0).await;
    assert!(alert.decide(&pool, (6, 20)).await);
    assert_eq!(alert.incidents(&pool).await, closed(&["recovery"]));
    alert.minutes(7..=9, 40.0).await;
    assert!(alert.decide(&pool, (9, 20)).await);
    assert_eq!(alert.intents(&pool, "recovery").await, 0);

    // The control: after the expiry, the same destination gets the recovery of a new incident.
    alert.minutes(10..=12, 80.0).await;
    assert!(alert.decide(&pool, (12, 20)).await);
    alert.observe(&pool, 0).await;
    alert.minutes(13..=15, 40.0).await;
    assert!(alert.decide(&pool, (15, 20)).await);
    assert_eq!(alert.incidents(&pool).await, closed(&["recovery"; 2]));
    assert_eq!(alert.intents(&pool, "recovery").await, 1);
    assert_nothing_sent(&pool).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h188_threshold_incident_that_no_notice_announced_gets_no_recovery_after_the_mute(
    pool: PgPool,
) {
    let alert = Fixture::new(&pool).await;
    alert.mute_until(&pool, 4).await;
    alert.minutes(1..=3, 80.0).await;
    assert!(alert.decide(&pool, (3, 20)).await);
    alert.minutes(4..=6, 40.0).await;
    assert!(alert.decide(&pool, (6, 20)).await);
    assert_eq!(alert.incidents(&pool).await, closed(&["recovery"]));
    for kind in ["opened", "current", "recovery"] {
        assert_eq!(alert.intents(&pool, kind).await, 0, "{kind}");
    }
    assert_nothing_sent(&pool).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h188_threshold_duplicate_recovery_rounds_close_one_incident_once(pool: PgPool) {
    let alert = Fixture::new(&pool).await;
    alert.minutes(1..=3, 80.0).await;
    assert!(alert.decide(&pool, (3, 20)).await);
    alert.observe(&pool, 0).await;
    alert.minutes(4..=6, 40.0).await;
    alert.move_to(6, 20);
    let decided = alert.now();
    let round =
        || evaluate_threshold_fixture(&pool, (device(), alert.rule), alert.hub.clock.as_ref());
    let (left, right) = tokio::join!(round(), round());
    assert!(left.unwrap() ^ right.unwrap());
    assert!(!round().await.unwrap());
    assert_eq!(
        alert.last_decision(&pool).await,
        ("below".to_owned(), Some(decided))
    );

    // A later complete window below has no incident to recover.
    alert.minutes(7..=7, 40.0).await;
    assert!(alert.decide(&pool, (7, 20)).await);
    assert_eq!(alert.intents(&pool, "recovery").await, 1);
    // A new episode is a new incident, not the recovered one.
    alert.minutes(8..=10, 80.0).await;
    assert!(alert.decide(&pool, (10, 20)).await);
    assert_eq!(
        alert.incidents(&pool).await,
        vec![Some("recovery".to_owned()), None]
    );
    assert_eq!(alert.intents(&pool, "opened").await, 4);
    assert_nothing_sent(&pool).await;
}
