//! H188: a mute that the separate Browser approves drives the next threshold decisions.

use anima_hub::schema::evaluate_threshold_fixture;
use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::super::super::decisions::{assert_nothing_sent, configured_rule, feed};
use super::{
    APPROVE, Daemons, PREPARE, PVE_01, REVIEW, agent_post, bind_profile, browser, configured, post,
    pushing_now, sign_in,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn h188_threshold_browser_approved_mute_gives_a_known_incident_one_fresh_current_notice(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let hub = Daemons::at(&pool, now).await;
    let daemon = hub.token_for(PVE_01).await;
    let generation = configured(&pool, now).await;
    bind_profile(&pool, generation).await;
    let agent = agent_key(&hub, now).await;
    let (rule, _) = configured_rule(&pool, generation).await;
    // The first whole minute after the source was enabled.
    let start = (now - TimeDelta::nanoseconds(1))
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap()
        + TimeDelta::minutes(1);
    let round =
        || evaluate_threshold_fixture(&pool, (PVE_01.parse().unwrap(), rule), hub.clock.as_ref());

    feed(&hub, &daemon, start, (1..=18, 80.0)).await;
    hub.clock.advance(TimeDelta::seconds(20));
    assert!(round().await.unwrap());
    assert_eq!(intents(&pool, "opened").await, 2);

    let until = start + TimeDelta::seconds(400);
    let approved = approve_mute(&pool, &hub, (&agent, rule), until).await;
    assert_eq!(approved["state"], "APPROVED", "{approved}");

    // Minutes 4 to 6 end before the expiry: the incident stays and no notice is due.
    feed(&hub, &daemon, start, (19..=36, 80.0)).await;
    hub.clock.advance(TimeDelta::seconds(20));
    assert!(round().await.unwrap());
    assert_eq!(intents(&pool, "current").await, 0);
    // Minute 8 begins after the expiry, so its window gives the one current notice.
    feed(&hub, &daemon, start, (37..=48, 80.0)).await;
    hub.clock.advance(TimeDelta::seconds(20));
    assert!(round().await.unwrap());
    let epochs: Vec<(Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "SELECT i.mute_epoch, r.mute_epoch FROM notifications.threshold_fixture_intents AS i
         JOIN checks.threshold_rules AS r ON r.id = i.rule_id WHERE i.kind = 'current'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(epochs.len(), 2);
    assert!(
        epochs
            .iter()
            .all(|(sent, rule)| sent.is_some() && sent == rule)
    );
    assert_nothing_sent(&pool).await;
}

async fn agent_key(hub: &Daemons, now: DateTime<Utc>) -> String {
    let key = hub
        .operate(
            super::super::CREATE,
            json!({ "input": { "name": "mute fixture", "scope": "WRITE", "madeFor": "AGENT",
            "permissions": ["DEVICE_THRESHOLD_REQUEST"], "expiresAt": now + TimeDelta::hours(2),
            "deviceThresholdScope": { "deviceId": PVE_01, "expiresAt": now + TimeDelta::hours(1) },
        } }),
        )
        .await;
    key["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The agent prepares the mute; a separately signed-in Browser reviews and approves it.
async fn approve_mute(
    pool: &PgPool,
    hub: &Daemons,
    (agent, rule): (&str, Uuid),
    until: DateTime<Utc>,
) -> Value {
    let revision: Uuid =
        sqlx::query_scalar("SELECT revision FROM checks.threshold_rules WHERE id = $1")
            .bind(rule)
            .fetch_one(pool)
            .await
            .unwrap();
    let web = browser(pool, hub);
    let proposal = json!({ "input": {
        "requestId": Uuid::new_v4(), "deviceId": PVE_01,
        "change": { "mute": { "rule": { "ruleId": rule, "expectedRevision": revision },
            "until": until } },
    }});
    let draft = agent_post(&web, agent, PREPARE, proposal).await;
    let request = &draft["data"]["prepareDeviceThresholdChange"];
    let cookie = sign_in(&web).await;
    let review = post(&web, REVIEW, json!({ "id": request["id"] }), Some(&cookie))
        .await
        .1;
    let intent = &review["data"]["deviceThresholdReview"]["approvalIntent"];
    let payload = json!({ "id": request["id"], "revision": request["revision"], "intent": intent });
    let answer = post(&web, APPROVE, payload, Some(&cookie)).await.1;
    answer["data"]["approveDeviceThresholdChange"].clone()
}

async fn intents(pool: &PgPool, kind: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM notifications.threshold_fixture_intents WHERE kind = $1",
    )
    .bind(kind)
    .fetch_one(pool)
    .await
    .unwrap()
}
