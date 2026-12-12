//! Whole-router regressions for one-use intent and exact write timing.

use anima_hub::clock::Clock as _;
use axum::Router;
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::super::super::decisions::configured_rule;
use super::{
    APPROVE, Daemons, ORIGIN, PREPARE, PVE_01, RECEIPT, REVIEW, agent_post, bind_profile, browser,
    browser_with_hosting, configured, counts, error, post, prepare_input, pushing_now,
    races::until_waiting, sign_in,
};

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_expired_browser_intent_stays_expired_across_rewind_and_restart(pool: PgPool) {
    let (hub, agent, _) = seed(&pool).await;
    let same_boot = browser(&pool, &hub);
    let proposal = prepare_input(Uuid::new_v4(), 7_500);
    let draft = agent_post(&same_boot, &agent, PREPARE, proposal.clone()).await;
    let request = &draft["data"]["prepareDeviceThresholdChange"];
    let cookie = sign_in(&same_boot).await;
    let payload = action(&same_boot, &cookie, request).await;

    let hosted = browser_with_hosting(&pool, &hub, true);
    let denied = post(&hosted, APPROVE, payload.clone(), Some(&cookie), ORIGIN)
        .await
        .1;
    assert_eq!(error(&denied).1, "NOT_FOUND");

    hub.clock.advance(TimeDelta::seconds(-1));
    let restarted = browser(&pool, &hub);
    let invalidated = post(&restarted, APPROVE, payload.clone(), Some(&cookie), ORIGIN)
        .await
        .1;
    assert_eq!(error(&invalidated).1, "CONFLICT");
    assert_restarted_pending(&restarted, (&agent, &cookie), (request, proposal)).await;
    hub.clock.advance(TimeDelta::seconds(1));
    hub.clock.advance(TimeDelta::seconds(121));
    let expired = post(&same_boot, APPROVE, payload.clone(), Some(&cookie), ORIGIN)
        .await
        .1;
    assert_eq!(error(&expired).1, "CONFLICT");
    let still_authorized =
        agent_post(&same_boot, &agent, RECEIPT, json!({ "id": request["id"] })).await;
    assert_eq!(
        still_authorized["data"]["deviceThresholdChange"]["state"],
        "PENDING"
    );
    hub.clock.advance(TimeDelta::seconds(-119));
    let rewound = post(&same_boot, APPROVE, payload, Some(&cookie), ORIGIN)
        .await
        .1;
    assert_eq!(error(&rewound).1, "CONFLICT");
    assert_eq!(counts(&pool).await, (2, 0, 0));
}

async fn assert_restarted_pending(
    restarted: &Router,
    (agent, cookie): (&str, &str),
    (request, proposal): (&Value, Value),
) {
    let retired = agent_post(restarted, agent, RECEIPT, json!({ "id": request["id"] })).await;
    assert_eq!(
        retired["data"]["deviceThresholdChange"]["state"], "INELIGIBLE",
        "{retired}"
    );
    let review = post(
        restarted,
        REVIEW,
        json!({ "id": request["id"] }),
        Some(cookie),
        ORIGIN,
    )
    .await
    .1;
    let terminal = &review["data"]["deviceThresholdReview"];
    assert_eq!(terminal["request"]["state"], "INELIGIBLE", "{review}");
    assert!(terminal["approvalIntent"].is_null());
    assert!(review.get("errors").is_none(), "{review}");
    let duplicate = agent_post(restarted, agent, PREPARE, proposal).await;
    assert_eq!(error(&duplicate).1, "CONFLICT");
    let new = agent_post(
        restarted,
        agent,
        PREPARE,
        prepare_input(Uuid::new_v4(), 7_500),
    )
    .await;
    let fresh = &new["data"]["prepareDeviceThresholdChange"];
    assert_eq!(fresh["state"], "PENDING", "{new}");
    assert_ne!(fresh["id"], request["id"]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_mute_deadline_fences_final_receipt_write_and_inert_retry(pool: PgPool) {
    let (hub, agent, generation) = seed(&pool).await;
    let (rule, _) = configured_rule(&pool, generation).await;
    let initial_revision: Uuid =
        sqlx::query_scalar("SELECT revision FROM checks.threshold_rules WHERE id = $1")
            .bind(rule)
            .fetch_one(&pool)
            .await
            .unwrap();
    let until = hub.clock.now() + TimeDelta::seconds(5);
    let proposal = json!({ "input": {
        "requestId": Uuid::new_v4(), "deviceId": PVE_01,
        "change": { "mute": { "rule": { "ruleId": rule, "expectedRevision": initial_revision },
            "until": until } },
    }});
    let web = browser(&pool, &hub);
    let draft = agent_post(&web, &agent, PREPARE, proposal.clone()).await;
    let request = &draft["data"]["prepareDeviceThresholdChange"];
    let cookie = sign_in(&web).await;
    let payload = action(&web, &cookie, request).await;

    let barrier = block_receipt(&pool).await;
    let ((), denied) = tokio::join!(
        async {
            until_waiting(&pool, "%UPDATE checks.threshold_fixture_requests%").await;
            hub.clock.advance(TimeDelta::seconds(6));
            barrier.commit().await.unwrap();
        },
        post(&web, APPROVE, payload, Some(&cookie), ORIGIN)
    );
    assert_eq!(error(&denied.1).1, "CONFLICT");
    let state: (Uuid, Option<chrono::DateTime<chrono::Utc>>) =
        sqlx::query_as("SELECT revision, mute_until FROM checks.threshold_rules WHERE id = $1")
            .bind(rule)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(state, (initial_revision, None));
    let retry = agent_post(&web, &agent, PREPARE, proposal).await;
    assert_eq!(retry, draft);
}

async fn seed(pool: &PgPool) -> (Daemons, String, Uuid) {
    let now = pushing_now(pool).await;
    let hub = Daemons::at(pool, now).await;
    hub.token_for(PVE_01).await;
    let generation = configured(pool, now).await;
    bind_profile(pool, generation).await;
    let key = hub
        .operate(
            super::super::CREATE,
            json!({ "input": { "name": "timing fixture", "scope": "WRITE", "madeFor": "AGENT",
            "permissions": ["DEVICE_THRESHOLD_REQUEST"], "expiresAt": now + TimeDelta::hours(2),
            "deviceThresholdScope": { "deviceId": PVE_01, "expiresAt": now + TimeDelta::hours(1) },
        } }),
        )
        .await;
    let agent = key["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap()
        .to_owned();
    (hub, agent, generation)
}

async fn action(router: &Router, cookie: &str, request: &Value) -> Value {
    let answer = post(
        router,
        REVIEW,
        json!({ "id": request["id"] }),
        Some(cookie),
        ORIGIN,
    )
    .await
    .1;
    let intent = answer["data"]["deviceThresholdReview"]["approvalIntent"]
        .as_str()
        .unwrap_or_else(|| panic!("a Browser review intent is missing: {answer}"));
    json!({ "id": request["id"], "revision": request["revision"], "intent": intent })
}

async fn block_receipt(pool: &PgPool) -> sqlx::Transaction<'_, sqlx::Postgres> {
    sqlx::raw_sql(
        "CREATE FUNCTION checks.threshold_fixture_hold_receipt() RETURNS trigger LANGUAGE plpgsql
         AS $$ BEGIN PERFORM pg_advisory_xact_lock(73425); RETURN NEW; END; $$;
         CREATE TRIGGER hold_threshold_fixture_receipt
           BEFORE UPDATE ON checks.threshold_fixture_requests
           FOR EACH ROW EXECUTE FUNCTION checks.threshold_fixture_hold_receipt();",
    )
    .execute(pool)
    .await
    .unwrap();
    let mut barrier = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(73425)")
        .execute(&mut *barrier)
        .await
        .unwrap();
    barrier
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_expired_pending_proposal_cannot_reopen_on_wall_rewind_or_elapsed_expiry(
    pool: PgPool,
) {
    let (hub, agent, _) = seed(&pool).await;
    let web = browser(&pool, &hub);
    let cookie = sign_in(&web).await;
    let draft = agent_post(&web, &agent, PREPARE, prepare_input(Uuid::new_v4(), 7_500)).await;
    let request = &draft["data"]["prepareDeviceThresholdChange"];
    let id = json!({ "id": request["id"] });
    hub.clock.advance(TimeDelta::minutes(16));
    let expired = agent_post(&web, &agent, RECEIPT, id.clone()).await;
    assert_eq!(expired["data"]["deviceThresholdChange"]["state"], "EXPIRED");
    hub.clock.advance(TimeDelta::minutes(-2));
    let rewound = post(&web, REVIEW, id, Some(&cookie), ORIGIN).await.1;
    assert_eq!(error(&rewound).1, "CONFLICT");

    hub.clock.advance(TimeDelta::minutes(3));
    let renewed = agent_post(&web, &agent, PREPARE, prepare_input(Uuid::new_v4(), 7_500)).await;
    let request = &renewed["data"]["prepareDeviceThresholdChange"];
    let request_id = request["id"].as_str().unwrap().parse::<Uuid>().unwrap();
    sqlx::query(
        "UPDATE checks.threshold_fixture_requests SET preparation_until_tick = 0 WHERE id = $1",
    )
    .bind(request_id)
    .execute(&pool)
    .await
    .unwrap();
    let id = json!({ "id": request_id });
    let elapsed = agent_post(&web, &agent, RECEIPT, id.clone()).await;
    assert_eq!(elapsed["data"]["deviceThresholdChange"]["state"], "EXPIRED");
    let review = post(&web, REVIEW, id, Some(&cookie), ORIGIN).await.1;
    let reviewed = &review["data"]["deviceThresholdReview"];
    assert_eq!(reviewed["request"]["state"], "EXPIRED", "{review}");
    assert!(reviewed["approvalIntent"].is_null());
    assert_eq!(counts(&pool).await, (2, 0, 0));
}
