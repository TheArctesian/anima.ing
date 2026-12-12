use anima_hub::schema::evaluate_threshold_fixture;
use chrono::{DurationRound as _, TimeDelta};
use sqlx::PgPool;

use super::{
    Daemons, PVE_01, configured, configured_rule, device, feed, intents, mute, pushing_now,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_new_episode_opened_during_mute_has_one_fresh_current_notice(pool: PgPool) {
    let start = pushing_now(&pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let hub = Daemons::at(&pool, start).await;
    let daemon = hub.token_for(PVE_01).await;
    let generation = configured(&pool, start).await;
    let (rule, _) = configured_rule(&pool, generation).await;
    let target = (device(), rule);

    feed(&hub, &daemon, start, (1..=18, 80.0)).await;
    hub.clock.advance(TimeDelta::seconds(20));
    assert!(
        evaluate_threshold_fixture(&pool, target, hub.clock.as_ref())
            .await
            .unwrap()
    );
    let _mute = mute(&pool, rule, start + TimeDelta::seconds(600)).await;

    feed(&hub, &daemon, start, (19..=36, 60.0)).await;
    hub.clock.advance(TimeDelta::seconds(20));
    assert!(
        evaluate_threshold_fixture(&pool, target, hub.clock.as_ref())
            .await
            .unwrap()
    );
    assert_eq!(intents(&pool, rule, "recovery").await, 0);

    feed(&hub, &daemon, start, (37..=54, 80.0)).await;
    hub.clock.advance(TimeDelta::seconds(20));
    assert!(
        evaluate_threshold_fixture(&pool, target, hub.clock.as_ref())
            .await
            .unwrap()
    );
    assert_eq!(intents(&pool, rule, "opened").await, 2);

    feed(&hub, &daemon, start, (55..=60, 80.0)).await;
    hub.clock.advance(TimeDelta::seconds(20));
    assert!(
        evaluate_threshold_fixture(&pool, target, hub.clock.as_ref())
            .await
            .unwrap()
    );
    assert_eq!(intents(&pool, rule, "current").await, 0);

    feed(&hub, &daemon, start, (61..=66, 80.0)).await;
    hub.clock.advance(TimeDelta::seconds(20));
    assert!(
        evaluate_threshold_fixture(&pool, target, hub.clock.as_ref())
            .await
            .unwrap()
    );
    assert_eq!(intents(&pool, rule, "current").await, 2);
    assert!(
        !evaluate_threshold_fixture(&pool, target, hub.clock.as_ref())
            .await
            .unwrap()
    );
    assert_eq!(intents(&pool, rule, "current").await, 2);
}
