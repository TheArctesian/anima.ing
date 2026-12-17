//! The device credential is restricted at the production /graphql entry, including after reissue.

use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::{
    daemon::harness::{DOCKER_HOST, Daemons, PVE_01},
    hub::start,
};

const ISSUE: &str =
    "mutation($device: ID!) { issueModelAddressCredential(device: $device) { device value } }";
const FIRST: &str = "mutation($device:ID!){
        issueModelAddressCredential(device:$device, firstUse:true){device value}
    }";
const REVOKE: &str = "mutation($device: ID!) { revokeModelAddressCredential(device: $device) }";
const FETCH: &str = "{ modelAddressKey { version value previousEndsAt } }";
const ROUTE: &str = "mutation($node: String) {
    routeModelRequest(model: \"qwen3\", node: $node, wait: 120) { code copy node { id } }
}";

pub(super) async fn issued(hub: &Daemons) -> String {
    let response = hub.operate(ISSUE, json!({"device": PVE_01})).await;
    let value = &response["data"]["issueModelAddressCredential"];
    assert!(
        value["device"] == PVE_01,
        "issue must echo the requested device"
    );
    value["value"]
        .as_str()
        .expect("credential issued")
        .to_owned()
}

fn refused(answer: &Value, code: &str) {
    assert!(
        answer["errors"][0]["extensions"]["code"] == code,
        "expected {code} refusal"
    );
    assert!(
        answer["data"].is_null(),
        "a refused operation returned data"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn rtr_004_listener_credentials_remain_bound_and_isolated_through_reissue_and_revocation(
    pool: PgPool,
) {
    let hub = Daemons::served(&pool, start()).await;
    let credential = issued(&hub).await;
    assert!(credential.starts_with("anima-ma-") && credential.len() == 52);

    let key = hub.graphql(Some(&credential), FETCH, json!({})).await;
    let current = &key["data"]["modelAddressKey"];
    assert!(
        current["value"]
            .as_str()
            .is_some_and(|value| value.starts_with("anima-mk-"))
    );
    assert!(current["version"] == 1 && current["previousEndsAt"].is_null());
    let operator = hub.operate(FETCH, json!({})).await;
    assert!(operator["data"].is_null() && operator["errors"].is_array());
    let catalog = hub
        .graphql(
            Some(&credential),
            "{ modelAddressModels { id } }",
            json!({}),
        )
        .await;
    assert_eq!(catalog["data"]["modelAddressModels"], json!([]));

    let mixed = hub
        .graphql(
            Some(&credential),
            "{ modelAddressModels { id } devices { id } }",
            json!({}),
        )
        .await;
    assert!(mixed["data"].is_null() && mixed["errors"].is_array());
    let own = hub
        .graphql(Some(&credential), ROUTE, json!({"node": PVE_01}))
        .await;
    assert_eq!(own["data"]["routeModelRequest"]["code"], "model_unknown");
    let foreign = hub
        .graphql(Some(&credential), ROUTE, json!({"node": DOCKER_HOST}))
        .await;
    assert_eq!(
        foreign["data"]["routeModelRequest"],
        json!({"code":"node_remote","copy":null,"node":null})
    );

    let api = hub.operate(
        "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }",
        json!({"input":{"name":"model fixture api","scope":"WRITE","madeFor":"USER","expiresAt": start() + TimeDelta::days(1)}}),
    ).await;
    let api = api["data"]["createApiKey"]["secret"]
        .as_str()
        .expect("API key issued");
    for query in [ISSUE, FIRST, REVOKE] {
        refused(
            &hub.graphql(Some(api), query, json!({"device": PVE_01}))
                .await,
            "FORBIDDEN",
        );
    }

    let replacement = issued(&hub).await;
    refused(
        &hub.graphql(Some(&credential), FETCH, json!({})).await,
        "UNAUTHENTICATED",
    );
    let rotated = hub
        .operate(
            "mutation { rotateModelKey { version previousEndsAt } }",
            json!({}),
        )
        .await;
    assert_eq!(rotated["data"]["rotateModelKey"]["version"], 2);
    let fresh = hub.graphql(Some(&replacement), FETCH, json!({})).await;
    assert_eq!(fresh["data"]["modelAddressKey"]["version"], 2);
    assert_eq!(
        fresh["data"]["modelAddressKey"]["previousEndsAt"],
        rotated["data"]["rotateModelKey"]["previousEndsAt"],
    );
    let fetched: Option<i32> = sqlx::query_scalar(
        "SELECT fetched_version FROM compute.model_address_credentials WHERE device_id = $1",
    )
    .bind(PVE_01.parse::<uuid::Uuid>().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(fetched, Some(2));

    assert_eq!(
        hub.operate(REVOKE, json!({"device": PVE_01})).await["data"]["revokeModelAddressCredential"],
        true
    );
    refused(
        &hub.graphql(Some(&replacement), FETCH, json!({})).await,
        "UNAUTHENTICATED",
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn rtr_037_usage_is_bound_atomic_idempotent_and_keeps_only_catalog_names(pool: PgPool) {
    const REPORT: &str = "mutation($records: [ModelUseInput!]!, $dropped: Int) {
        reportModelUse(records: $records, dropped: $dropped)
    }";
    let hub = Daemons::served(&pool, start()).await;
    let credential = issued(&hub).await;
    let first = json!({
        "id":"0192f6aa-0000-7000-8000-000000000021", "startedAt":start(),
        "durationMs":120, "endpoint":"chat_completions", "model":"synthetic noncatalog text",
        "waitedMs":0, "outcome":"model_unknown"
    });
    let mut foreign = first.clone();
    foreign["id"] = json!("0192f6aa-0000-7000-8000-000000000022");
    foreign["node"] = json!(DOCKER_HOST);
    let rejected = hub
        .graphql(
            Some(&credential),
            REPORT,
            json!({"records": [first, foreign], "dropped": 5}),
        )
        .await;
    refused(&rejected, "VALIDATION");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM compute.model_address_uses")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0, "one foreign node rolls back the entire batch");

    let variables = json!({"records":[first],"dropped":5});
    let operator = hub.operate(REPORT, variables.clone()).await;
    assert!(operator["data"].is_null() && operator["errors"].is_array());
    for _ in 0..2 {
        let accepted = hub
            .graphql(Some(&credential), REPORT, variables.clone())
            .await;
        assert_eq!(accepted["data"]["reportModelUse"], true, "{accepted}");
    }
    let mut changed = variables;
    changed["records"][0]["durationMs"] = json!(200);
    changed["dropped"] = json!(20);
    assert_eq!(
        hub.graphql(Some(&credential), REPORT, changed).await["data"]["reportModelUse"],
        true
    );
    let stored: Vec<(String, String, i64, i32)> = sqlx::query_as(
        "SELECT record.computer_id::text, record.model, record.duration_ms, batch.dropped
         FROM compute.model_address_uses record
         JOIN compute.model_address_usage_drops batch ON batch.computer_id = record.computer_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(stored, [(PVE_01.to_owned(), "unknown".to_owned(), 120, 5)]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn ch22_first_use_requires_enrolment_and_never_replaces_or_restores_access(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let vars = json!({"device": PVE_01});
    refused(&hub.operate(FIRST, vars.clone()).await, "CONFLICT");
    hub.token_for(PVE_01).await;
    let (one, two) = tokio::join!(
        hub.operate(FIRST, vars.clone()),
        hub.operate(FIRST, vars.clone())
    );
    let (accepted, blocked) = if one["errors"].is_null() {
        (one, two)
    } else {
        (two, one)
    };
    refused(&blocked, "CONFLICT");
    let issued = &accepted["data"]["issueModelAddressCredential"];
    assert_eq!(issued["device"], PVE_01);
    let key = issued["value"].as_str().expect("first registration");
    refused(&hub.operate(FIRST, vars.clone()).await, "CONFLICT");
    let catalog = hub
        .graphql(Some(key), "{ modelAddressModels { id } }", json!({}))
        .await;
    assert_eq!(catalog["data"]["modelAddressModels"], json!([]));
    let revoked = hub.operate(REVOKE, vars.clone()).await;
    assert_eq!(revoked["data"]["revokeModelAddressCredential"], true);
    refused(&hub.operate(FIRST, vars.clone()).await, "CONFLICT");
    let explicit = hub.operate(ISSUE, vars.clone()).await;
    assert!(explicit["data"]["issueModelAddressCredential"]["value"].is_string());
    refused(&hub.operate(FIRST, vars).await, "CONFLICT");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn ch22_upgrade_preserves_a_revocation_before_first_use_existed(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    hub.token_for(PVE_01).await;
    let vars = json!({"device": PVE_01});
    issued(&hub).await;
    let revoked = hub.operate(REVOKE, vars.clone()).await;
    assert_eq!(revoked["data"]["revokeModelAddressCredential"], true);

    // Rebuild only the new table from the existing device, audit and credential rows.
    sqlx::query("DROP TABLE compute.model_address_registrations")
        .execute(&pool)
        .await
        .unwrap();
    sqlx::raw_sql(include_str!(
        "../../../migrations/1047_model_address_registration.sql"
    ))
    .execute(&pool)
    .await
    .unwrap();
    refused(&hub.operate(FIRST, vars).await, "CONFLICT");
}
