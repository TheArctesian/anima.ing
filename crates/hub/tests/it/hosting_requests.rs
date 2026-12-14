mod catalogue_overrides;
mod removals;
mod routes;

use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::{
    PgPool, Postgres,
    testing::{TestArgs, TestSupport},
};

use crate::hub::{Hub, set_operator, start};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000002";
const PREPARE: &str = "mutation($input: HostingRequestInput!) {
    prepareHostingRequest(input: $input) { id revision state blocker reviewPath deviceId }
}";
const STATUS: &str = "query($id: ID!) { hostingRequest(id: $id) { state deviceId } }";
const REVIEW: &str = "query($id: ID!) { hostingReview(id: $id) { state deviceId } }";

async fn key(hub: &Hub, login: &str, name: &str, permissions: &[&str]) -> String {
    let result = hub
        .post(
            Some(login),
            "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }",
            json!({ "input": {
                "name": name,
                "scope": "WRITE",
                "madeFor": "AGENT",
                "expiresAt": start() + TimeDelta::days(1),
                "permissions": permissions,
            }}),
        )
        .await;
    result["data"]["createApiKey"]["secret"]
        .as_str()
        .expect("created requester key")
        .to_owned()
}

async fn catalogue_intent(hub: &Hub, token: &str, entry: &str) -> Value {
    let metadata = hub
        .post(
            Some(token),
            "query($id: String!) { catalogueEntry(id: $id) { hostingRevision } }",
            json!({ "id": entry }),
        )
        .await;
    json!({ "input": { "catalogueInstall": {
        "entryId": entry,
        "deviceId": DEVICE,
        "recipeRevision": metadata["data"]["catalogueEntry"]["hostingRevision"],
    }}})
}

fn error(response: &Value) -> &Value {
    &response["errors"][0]["extensions"]["code"]
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../fixtures", scripts("devices"))
)]
async fn h65_an_opted_in_key_can_prepare_and_read_only_its_own_request(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let requester = key(&hub, &login, "hosting-agent", &["HOSTING_REQUEST"]).await;
    let other = key(&hub, &login, "other-agent", &["HOSTING_REQUEST"]).await;
    let plain = key(&hub, &login, "ordinary-agent", &[]).await;
    let intent = catalogue_intent(&hub, &requester, "vaultwarden").await;
    let refused = hub.post(Some(&plain), PREPARE, intent.clone()).await;
    assert_eq!(error(&refused), "FORBIDDEN");

    let result = hub.post(Some(&requester), PREPARE, intent).await;
    let row = &result["data"]["prepareHostingRequest"];
    let id = row["id"].as_str().expect("a Hosting request ID");
    assert_eq!(row["reviewPath"], format!("/hosting/requests/{id}"));
    assert_eq!(row["deviceId"], DEVICE);
    assert_eq!(row["state"], "PENDING_REVIEW");
    assert_eq!(row["blocker"], "OPERATOR_APPROVAL_REQUIRED");

    let variables = json!({ "id": id });
    let own = hub.post(Some(&requester), STATUS, variables.clone()).await;
    assert_eq!(own["data"]["hostingRequest"]["deviceId"], DEVICE);
    let foreign = hub.post(Some(&other), STATUS, variables.clone()).await;
    let unknown = hub
        .post(Some(&other), STATUS, json!({ "id": uuid::Uuid::nil() }))
        .await;
    assert_eq!(foreign, unknown);
    assert_eq!(foreign["data"]["hostingRequest"], Value::Null);
    let denied_review = hub.post(Some(&login), REVIEW, variables).await;
    assert_eq!(error(&denied_review), "FORBIDDEN");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../fixtures", scripts("devices"))
)]
async fn h65_expiry_and_recipe_revision_do_not_queue_an_install(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let requester = key(&hub, &login, "hosting-agent", &["HOSTING_REQUEST"]).await;
    let intent = catalogue_intent(&hub, &requester, "vaultwarden").await;
    let mut stale = intent.clone();
    stale["input"]["catalogueInstall"]["recipeRevision"] = json!("old revision");
    let rejected = hub.post(Some(&requester), PREPARE, stale).await;
    assert_eq!(error(&rejected), "CONFLICT");
    let result = hub.post(Some(&requester), PREPARE, intent).await;
    let id = &result["data"]["prepareHostingRequest"]["id"];
    let later = Hub::new(&pool, start() + TimeDelta::minutes(30));
    let expired = later
        .post(Some(&requester), STATUS, json!({ "id": id }))
        .await;
    assert_eq!(expired["data"]["hostingRequest"]["state"], "EXPIRED");

    let jobs: i64 = sqlx::query_scalar("select count(*) from jobs.jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(jobs, 0);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../fixtures", scripts("devices"))
)]
async fn h65_a_second_hub_cannot_read_or_authenticate_a_foreign_request(pool: PgPool) {
    let context = Postgres::test_context(&TestArgs::new(concat!(
        module_path!(),
        "::h65_a_second_hub_cannot_read_or_authenticate_a_foreign_request::second"
    )))
    .await
    .unwrap();
    let other_pool = context
        .pool_opts
        .connect_with(context.connect_opts)
        .await
        .unwrap();
    anima_hub::MIGRATIONS.run(&other_pool).await.unwrap();

    set_operator(&pool).await;
    set_operator(&other_pool).await;
    let hub = Hub::new(&pool, start());
    let other = Hub::new(&other_pool, start());
    let requester = key(&hub, &hub.token().await, "hosting", &["HOSTING_REQUEST"]).await;
    let other_key = key(
        &other,
        &other.token().await,
        "hosting",
        &["HOSTING_REQUEST"],
    )
    .await;
    let intent = catalogue_intent(&hub, &requester, "vaultwarden").await;
    let prepared = hub.post(Some(&requester), PREPARE, intent).await;
    let id = prepared["data"]["prepareHostingRequest"]["id"]
        .as_str()
        .unwrap();
    let variables = json!({ "id": id });

    let foreign_key = other
        .post(Some(&requester), STATUS, variables.clone())
        .await;
    assert_eq!(error(&foreign_key), "UNAUTHENTICATED");
    let foreign_request = other.post(Some(&other_key), STATUS, variables).await;
    let missing = other
        .post(Some(&other_key), STATUS, json!({ "id": uuid::Uuid::nil() }))
        .await;
    assert_eq!(foreign_request, missing);
    assert_eq!(foreign_request["data"]["hostingRequest"], Value::Null);

    drop(other);
    other_pool.close().await;
    Postgres::cleanup_test(&context.db_name).await.unwrap();
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../fixtures", scripts("devices"))
)]
async fn h74_hosting_permission_cannot_queue_directly_or_prepare_restricted_recipes(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let requester = key(&hub, &login, "catalogue-agent", &["HOSTING_REQUEST"]).await;
    let direct = hub
        .post(
            Some(&requester),
            "mutation($deviceId: ID!) {
                installCatalogueEntry(deviceId: $deviceId, entryId: \"vaultwarden\") {
                    apply { id }
                }
            }",
            json!({ "deviceId": DEVICE }),
        )
        .await;
    assert_eq!(error(&direct), "FORBIDDEN", "{direct}");

    for (entry, reason) in [
        ("code-server", "root in its container"),
        ("jellyfin", "Anima did not test this entry"),
    ] {
        let intent = catalogue_intent(&hub, &requester, entry).await;
        let refused = hub.post(Some(&requester), PREPARE, intent).await;
        assert_eq!(error(&refused), "CONFLICT", "{refused}");
        let message = refused["errors"][0]["message"]
            .as_str()
            .expect("the fixed recipe refusal");
        assert!(message.contains(reason), "{refused}");
    }

    let jobs: i64 = sqlx::query_scalar("select count(*) from jobs.jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(jobs, 0);
}
