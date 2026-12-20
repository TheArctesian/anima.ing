//! Without a new current summary, no decision opens or recovers an incident from old values.

use sqlx::PgPool;

use super::{Fixture, PVE_01, assert_nothing_sent};
use crate::daemon::batches::samples_of;

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h188_threshold_late_round_never_opens_an_incident_from_an_older_complete_window(
    pool: PgPool,
) {
    let alert = Fixture::new(&pool).await;
    alert.minutes(1..=3, 80.0).await;
    // The round for the window that ends at minute 3 is missed. The next round sees only the
    // newest window, in which minute 4 has no summary.
    assert!(alert.decide(&pool, (3, 85)).await);
    assert_eq!(alert.incidents(&pool).await, Vec::<Option<String>>::new());
    assert_eq!(alert.last_decision(&pool).await.0, "unknown");
    assert_eq!(alert.intents(&pool, "opened").await, 0);

    // Fresh complete minutes of the same values open the incident.
    alert.minutes(5..=7, 80.0).await;
    assert!(alert.decide(&pool, (7, 20)).await);
    assert_eq!(alert.incidents(&pool).await, vec![None]);
    assert_eq!(alert.intents(&pool, "opened").await, 2);
    assert_nothing_sent(&pool).await;
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h188_threshold_buffered_summaries_after_a_silence_never_recover_an_incident(pool: PgPool) {
    let alert = Fixture::new(&pool).await;
    alert.minutes(1..=3, 80.0).await;
    assert!(alert.decide(&pool, (3, 20)).await);
    alert.observe(&pool, 0).await;

    // The source is silent and no round runs. Then the daemon sends its buffered summaries of
    // minutes 7 to 9 after the receipt limit of each minute. K8 keeps them for the graph.
    alert.move_to(9, 25);
    alert.buffered(7..=9, 40.0).await;
    assert_eq!(samples_of(&pool, PVE_01).await, 36);
    assert!(alert.decide(&pool, (9, 25)).await);
    assert_eq!(alert.last_decision(&pool).await.0, "unknown");
    assert_eq!(alert.incidents(&pool).await, vec![None]);
    assert_eq!(alert.intents(&pool, "recovery").await, 0);

    // The same values, received in time, recover the incident.
    alert.minutes(10..=12, 40.0).await;
    assert!(alert.decide(&pool, (12, 20)).await);
    assert_eq!(
        alert.incidents(&pool).await,
        vec![Some("recovery".to_owned())]
    );
    assert_eq!(alert.intents(&pool, "recovery").await, 1);
    assert_nothing_sent(&pool).await;
}
