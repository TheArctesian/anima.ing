//! A threshold permission is only useful with a live exact scoped fixture grant.

use anima_hub::{clock::Clock as _, schema::evaluate_threshold_fixture};
use chrono::{DurationRound as _, TimeDelta};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{
    Daemons, PVE_01, configured,
    decisions::{configured_rule, feed},
    device, pushing_now,
};
use crate::{daemon::harness::DOCKER_HOST, hub::error};

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod approval;
mod bounds;
mod linked;

const CREATE: &str = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
const READ: &str = "query($id: ID!) {
    deviceThresholdAlerts(deviceId: $id) {
        id metric thresholdBasisPoints deliveryMuted incident { id }
        evidence { state expectedSlots observedSlots minuteMeansPercent }
    }
}";

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_scoped_read_requires_the_exact_current_disposable_profile(pool: PgPool) {
    let start = pushing_now(&pool)
        .await
        .duration_trunc(TimeDelta::minutes(1))
        .unwrap();
    let daemons = Daemons::at(&pool, start).await;
    let token = daemons.token_for(PVE_01).await;
    let generation = configured(&pool, start).await;
    bind_profile(&pool, generation).await;
    let (rule, _) = configured_rule(&pool, generation).await;
    feed(&daemons, &token, start, (1..=18, 75.0)).await;
    daemons.clock.advance(TimeDelta::seconds(20));
    assert!(
        evaluate_threshold_fixture(&pool, (device(), rule), daemons.clock.as_ref())
            .await
            .unwrap()
    );

    let key = create(&daemons, true, true).await;
    let agent = key["data"]["createApiKey"]["secret"]
        .as_str()
        .expect("issued scoped key");
    let exact = daemons
        .graphql(Some(agent), READ, json!({ "id": PVE_01 }))
        .await;
    assert_eq!(exact, daemons.operate(READ, json!({ "id": PVE_01 })).await);
    let rows = exact["data"]["deviceThresholdAlerts"].as_array().unwrap();
    assert_eq!(rows.len(), 1);
    let evidence = &rows[0]["evidence"];
    assert_eq!(evidence["state"], "ABOVE");
    assert_eq!(evidence["observedSlots"], 18);
    assert_eq!(evidence["minuteMeansPercent"], json!([75.0, 75.0, 75.0]));

    let foreign = daemons
        .graphql(Some(agent), READ, json!({ "id": DOCKER_HOST }))
        .await;
    let unknown = daemons
        .graphql(Some(agent), READ, json!({ "id": Uuid::new_v4() }))
        .await;
    assert_eq!(error(&foreign), error(&unknown));
    assert_eq!(error(&foreign).1, "NOT_FOUND");

    daemons.clock.advance(TimeDelta::seconds(31));
    let expired = daemons
        .graphql(Some(agent), READ, json!({ "id": PVE_01 }))
        .await;
    assert_eq!(error(&expired), error(&unknown));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_read_marker_and_scope_must_be_issued_together(pool: PgPool) {
    let daemons = Daemons::at(&pool, pushing_now(&pool).await).await;
    assert_eq!(error(&create(&daemons, true, false).await).1, "VALIDATION");
    assert_eq!(error(&create(&daemons, false, true).await).1, "VALIDATION");
    assert_eq!(error(&create(&daemons, true, true).await).1, "VALIDATION");
    let plain = create(&daemons, false, false).await;
    let key = plain["data"]["createApiKey"]["secret"].as_str().unwrap();
    let refused = daemons
        .graphql(Some(key), READ, json!({ "id": PVE_01 }))
        .await;
    assert_eq!(error(&refused).1, "FORBIDDEN");

    // Reproduce metadata restored without its derived grant.
    sqlx::query(
        "UPDATE access.api_tokens SET permissions = ARRAY['DEVICE_THRESHOLD_REQUEST']
         WHERE name = 'fixture-threshold'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let without_grant = daemons
        .graphql(Some(key), READ, json!({ "id": PVE_01 }))
        .await;
    assert_eq!(error(&without_grant).1, "NOT_FOUND");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn k8_threshold_scoped_read_does_not_outlive_its_profile_incarnation(pool: PgPool) {
    let start = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, start).await;
    daemons.token_for(PVE_01).await;
    let source = configured(&pool, start).await;
    bind_profile(&pool, source).await;
    let issued = create(&daemons, true, true).await;
    let token = issued["data"]["createApiKey"]["secret"].as_str().unwrap();
    let before = daemons
        .graphql(Some(token), READ, json!({ "id": PVE_01 }))
        .await;
    assert_eq!(before["data"]["deviceThresholdAlerts"], json!([]));

    sqlx::query("DELETE FROM metrics.threshold_fixture_profiles WHERE device_id = $1")
        .bind(device())
        .execute(&pool)
        .await
        .unwrap();
    let replacement = configured(&pool, start).await;
    bind_profile(&pool, replacement).await;
    let refused = daemons
        .graphql(Some(token), READ, json!({ "id": PVE_01 }))
        .await;
    assert_eq!(error(&refused).1, "NOT_FOUND");
}

async fn create(daemons: &Daemons, marker: bool, grant: bool) -> Value {
    let now = daemons.clock.now();
    let mut input = json!({
        "name": "fixture-threshold",
        "scope": "WRITE",
        "madeFor": "AGENT",
        "expiresAt": now + TimeDelta::hours(1),
    });
    if marker {
        input["permissions"] = json!(["DEVICE_THRESHOLD_REQUEST"]);
    }
    if grant {
        input["deviceThresholdScope"] = json!({
            "deviceId": PVE_01,
            "expiresAt": now + TimeDelta::seconds(30),
        });
    }
    daemons.operate(CREATE, json!({ "input": input })).await
}

async fn bind_profile(pool: &PgPool, generation: Uuid) {
    sqlx::query(
        "WITH seeded AS (
            INSERT INTO metrics.threshold_fixture_profiles
                (device_id, generation, device_generation, enrollment_generation, admitted_at)
            SELECT d.id, gen_random_uuid(), d.threshold_source_generation, a.threshold_enrollment_generation, now()
            FROM devices.devices AS d JOIN metrics.daemons AS a ON a.device_id = d.id
            WHERE d.id = $1 RETURNING generation
         )
         UPDATE metrics.threshold_sources
         SET fixture_profile_generation = seeded.generation FROM seeded
         WHERE threshold_sources.generation = $2",
    )
    .bind(device())
    .bind(generation)
    .execute(pool)
    .await
    .unwrap();
}
