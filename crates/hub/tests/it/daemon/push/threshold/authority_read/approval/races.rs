//! Change authorization or exact destination generation while confirmation is waiting.

use std::time::Duration;

use anima_hub::schema::evaluate_threshold_fixture;
use axum::Router;
use chrono::{DurationRound as _, TimeDelta};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::super::super::{decisions::feed, device};

use super::{
    APPROVE, Daemons, ORIGIN, PREPARE, PVE_01, REVIEW, agent_post, bind_profile, browser,
    configured, counts, create, error, post, prepare_input, pushing_now, sign_in,
};

pub(super) async fn refuse_expired_consumed_replay(
    pool: &PgPool,
    hub: &Daemons,
    web: &Router,
    cookie: &str,
    replay: Value,
) {
    let request = replay["id"].as_str().unwrap().parse::<Uuid>().unwrap();
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM checks.threshold_fixture_requests WHERE id = $1 FOR UPDATE")
        .bind(request)
        .execute(&mut *tx)
        .await
        .unwrap();
    let ((), outcome) = tokio::join!(
        async {
            until_waiting(pool, "%checks.threshold_fixture_requests%FOR UPDATE").await;
            hub.clock.advance(TimeDelta::seconds(31));
            tx.commit().await.unwrap();
        },
        post(web, APPROVE, replay, Some(cookie), ORIGIN)
    );
    assert_eq!(error(&outcome.1).1, "NOT_FOUND", "{}", outcome.1);
    assert_eq!(counts(pool).await, (1, 1, 0));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_approval_refuses_saved_intent_when_same_destination_is_regranted(
    pool: PgPool,
) {
    let now = pushing_now(&pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let hub = Daemons::at(&pool, now).await;
    let daemon = hub.token_for(PVE_01).await;
    let generation = configured(&pool, now).await;
    bind_profile(&pool, generation).await;
    let key = create(&hub, true, true).await;
    let agent = key["data"]["createApiKey"]["secret"].as_str().unwrap();
    let destination = seed_destination(&pool).await;
    let mut proposal = prepare_input(Uuid::new_v4(), 7_500);
    proposal["input"]["change"]["create"]["destinationIds"] = json!([destination]);
    let web = browser(&pool, &hub);
    let draft = agent_post(&web, agent, PREPARE, proposal).await;
    let request = &draft["data"]["prepareDeviceThresholdChange"];
    let cookie = sign_in(&web).await;
    let first = post(
        &web,
        REVIEW,
        json!({ "id": request["id"] }),
        Some(&cookie),
        ORIGIN,
    )
    .await
    .1;
    let exact = &first["data"]["deviceThresholdReview"];
    assert_eq!(exact["destinationIds"], json!([destination]), "{first}");
    let payload = json!({ "id": request["id"], "revision": request["revision"],
        "intent": exact["approvalIntent"].as_str().unwrap() });

    let mut barrier = pool.begin().await.unwrap();
    regrant(&mut barrier, destination).await;
    let ((), result) = tokio::join!(
        async {
            until_waiting(
                &pool,
                "%notifications.threshold_fixture_destinations%FOR SHARE",
            )
            .await;
            barrier.commit().await.unwrap();
        },
        post(&web, APPROVE, payload, Some(&cookie), ORIGIN)
    );
    assert_eq!(error(&result.1).1, "CONFLICT", "{}", result.1);
    assert_eq!(counts(&pool).await, (1, 0, 0));

    let renewed = post(
        &web,
        REVIEW,
        json!({ "id": request["id"] }),
        Some(&cookie),
        ORIGIN,
    )
    .await
    .1;
    let approved = post(
        &web,
        APPROVE,
        json!({ "id": request["id"], "revision": request["revision"],
                 "intent": renewed["data"]["deviceThresholdReview"]["approvalIntent"] }),
        Some(&cookie),
        ORIGIN,
    )
    .await
    .1;
    let rule = approved["data"]["approveDeviceThresholdChange"]["ruleId"]
        .as_str()
        .expect("reviewed rule")
        .parse::<Uuid>()
        .unwrap();
    assert_pin_survives_replacement(&pool, (rule, destination)).await;
    feed(&hub, &daemon, now, (1..=18, 80.0)).await;
    hub.clock.advance(TimeDelta::seconds(20));
    assert!(
        evaluate_threshold_fixture(&pool, (device(), rule), hub.clock.as_ref())
            .await
            .unwrap()
    );
    assert_eq!(counts(&pool).await, (1, 1, 0));
    let open_incidents: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM checks.threshold_incidents WHERE rule_id = $1 AND closed_at IS NULL",
    )
    .bind(rule)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        open_incidents, 1,
        "a replaced destination must suppress delivery independently"
    );
}

async fn assert_pin_survives_replacement(pool: &PgPool, (rule, destination): (Uuid, Uuid)) {
    let mut change = pool.begin().await.unwrap();
    regrant(&mut change, destination).await;
    let stale_verified_pin: bool = sqlx::query_scalar(
        "SELECT pin.grant_id <> live.grant_id
         FROM checks.threshold_fixture_rule_destinations AS pin
         JOIN notifications.threshold_fixture_destinations AS live USING (channel_id)
         WHERE pin.rule_id = $1 AND pin.channel_id = $2",
    )
    .bind(rule)
    .bind(destination)
    .fetch_one(&mut *change)
    .await
    .unwrap();
    assert!(stale_verified_pin);
    change.commit().await.unwrap();
}

async fn regrant(conn: &mut sqlx::PgConnection, destination: Uuid) {
    sqlx::query("DELETE FROM notifications.threshold_fixture_destinations WHERE channel_id = $1")
        .bind(destination)
        .execute(&mut *conn)
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO notifications.threshold_fixture_destinations (channel_id, grant_id)
         VALUES ($1, gen_random_uuid())",
    )
    .bind(destination)
    .execute(conn)
    .await
    .unwrap();
}

async fn seed_destination(pool: &PgPool) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "WITH channel AS (
            INSERT INTO notifications.channels (id, name, kind)
            VALUES ($1, 'Disposable threshold destination', 'webhook') RETURNING id
         )
         INSERT INTO notifications.threshold_fixture_destinations (channel_id, grant_id)
         SELECT id, gen_random_uuid() FROM channel",
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
    id
}

pub(super) async fn until_waiting(pool: &PgPool, query: &str) {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let waiting: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity WHERE datname = current_database()
                                 AND wait_event_type = 'Lock' AND query LIKE $1)",
            )
            .bind(query)
            .fetch_one(pool)
            .await
            .unwrap();
            if waiting {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the exact approval lock wait");
}
