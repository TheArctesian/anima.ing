//! HOST-056 through the hub API: the skip of one update is a record of the hub, open to a write
//! credential, with one audit entry for each change (task H319). The rule that ends a skip of an
//! image is tested in the crate, against a stand-in registry (`work/containers/tests/skips.rs`).

use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::DOCKER_HOST;
use crate::hub::{Hub, error, set_operator, start};

const DIGEST: &str = "sha256:3136cbb572a3282f84719ef92f23b8528ea461e632965f72699e2301343339c0";
const LATER: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000001";
const NGINX: &str = "docker.io/library/nginx:latest";
const SKIP: &str = "mutation($target: UpdateSkipTarget!, $skipped: String!) { \
    skipUpdate(target: $target, skipped: $skipped) { deviceId kind subject skipped skippedAt } }";
const UNSKIP: &str = "mutation($target: UpdateSkipTarget!) { unskipUpdate(target: $target) }";
const SKIPS: &str =
    "query($deviceId: ID!) { updateSkips(deviceId: $deviceId) { kind subject skipped } }";
const AUDIT: &str = "{ audit(first: 20) { edges { node { action targetId change } } } }";

async fn signed_in(pool: &PgPool) -> (Hub, String) {
    set_operator(pool).await;
    let hub = Hub::new(pool, start());
    let token = hub.token().await;
    (hub, token)
}

fn target(kind: &str, subject: &str) -> Value {
    json!({ "deviceId": DOCKER_HOST, "kind": kind, "subject": subject })
}

async fn skip(hub: &Hub, token: &str, target: Value, skipped: &str) -> Value {
    let variables = json!({ "target": target, "skipped": skipped });
    hub.post(Some(token), SKIP, variables).await
}

async fn skips(hub: &Hub, token: &str) -> Value {
    let listed = hub
        .post(Some(token), SKIPS, json!({ "deviceId": DOCKER_HOST }))
        .await;
    assert!(listed["errors"].is_null(), "{listed}");
    listed["data"]["updateSkips"].clone()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn host_056_the_operator_skips_one_update_and_takes_the_skip_back(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let made = skip(&hub, &token, target("IMAGE_DIGEST", "nginx"), DIGEST).await;
    let made = &made["data"]["skipUpdate"];
    assert_eq!(
        (
            &made["deviceId"],
            &made["kind"],
            &made["subject"],
            &made["skipped"]
        ),
        (
            &json!(DOCKER_HOST),
            &json!("IMAGE_DIGEST"),
            &json!(NGINX),
            &json!(DIGEST)
        )
    );
    assert_eq!(made["skippedAt"], json!(start().to_rfc3339()));
    let again = skip(&hub, &token, target("IMAGE_DIGEST", NGINX), LATER).await;
    assert!(again["errors"].is_null(), "{again}");
    let one = json!([{ "kind": "IMAGE_DIGEST", "subject": NGINX, "skipped": LATER }]);
    assert_eq!(skips(&hub, &token).await, one);

    let unskip = |subject: &'static str| {
        let variables = json!({ "target": target("IMAGE_DIGEST", subject) });
        hub.post(Some(&token), UNSKIP, variables)
    };
    assert_eq!(unskip("nginx:latest").await["data"]["unskipUpdate"], true);
    assert_eq!(unskip(NGINX).await["data"]["unskipUpdate"], false);
    assert_eq!(skips(&hub, &token).await, json!([]));

    let audit = hub.post(Some(&token), AUDIT, json!({})).await;
    let entries: Vec<&Value> = audit["data"]["audit"]["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|edge| &edge["node"])
        .filter(|node| node["change"]["kind"] == "image_digest")
        .collect();
    let actions: Vec<&Value> = entries.iter().map(|node| &node["action"]).collect();
    assert_eq!(
        actions,
        [&json!("delete"), &json!("create"), &json!("create")],
        "{audit}"
    );
    assert!(entries.iter().all(|node| node["targetId"] == DOCKER_HOST));
    assert!(
        entries
            .iter()
            .all(|node| node["change"]["subject"] == NGINX)
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn host_056_a_skip_of_a_catalogue_entry_holds_its_pinned_version(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let listed = &anima_hub::work::catalogue::entries()[0];
    let (id, version) = (listed.entry.id.as_str(), listed.entry.version.as_str());
    let older = skip(
        &hub,
        &token,
        target("ENTRY_VERSION", id),
        "0.0.0-not-pinned",
    )
    .await;
    assert_eq!(error(&older).1, "VALIDATION");
    let made = skip(&hub, &token, target("ENTRY_VERSION", id), version).await;
    assert!(made["errors"].is_null(), "{made}");
    let listed = json!([{ "kind": "ENTRY_VERSION", "subject": id, "skipped": version }]);
    assert_eq!(skips(&hub, &token).await, listed);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn host_056_what_is_not_an_update_is_refused(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let refusals = [
        (target("IMAGE_DIGEST", "nginx"), "latest"),
        (target("IMAGE_DIGEST", "registry.example.com/app:1"), DIGEST),
        (target("IMAGE_DIGEST", &format!("nginx@{DIGEST}")), DIGEST),
        (target("ENTRY_VERSION", "no-such-entry"), "1.0.0"),
    ];
    for (target, skipped) in refusals {
        let refused = skip(&hub, &token, target, skipped).await;
        assert_eq!(error(&refused).1, "VALIDATION", "{refused}");
    }
    let mut elsewhere = target("IMAGE_DIGEST", "nginx");
    elsewhere["deviceId"] = json!("0190a000-0000-7000-8002-0000000000ff");
    let unknown = skip(&hub, &token, elsewhere, DIGEST).await;
    assert_eq!(error(&unknown).1, "NOT_FOUND");
    assert_eq!(skips(&hub, &token).await, json!([]));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn host_056_a_read_key_reads_the_skips_and_changes_none(pool: PgPool) {
    let (hub, token) = signed_in(&pool).await;
    let input = json!({ "input": { "name": "reader", "scope": "READ", "madeFor": "USER",
        "expiresAt": start() + TimeDelta::days(1) } });
    let made = hub
        .post(
            Some(&token),
            "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }",
            input,
        )
        .await;
    let key = made["data"]["createApiKey"]["secret"].as_str().unwrap();
    assert_eq!(skips(&hub, key).await, json!([]));
    let refused = skip(&hub, key, target("IMAGE_DIGEST", "nginx"), DIGEST).await;
    assert_eq!(error(&refused).1, "FORBIDDEN", "{refused}");
    assert_eq!(skips(&hub, &token).await, json!([]));
}
