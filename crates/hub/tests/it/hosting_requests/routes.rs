use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{DEVICE, error, key};
use crate::hub::{Hub, set_operator, start};

const APP: &str = "0190a000-0000-7000-8009-000000000001";
const PREPARE: &str = "mutation($input: HostingRouteProposalInput!) {
    prepareHostingRouteRequest(input: $input) { id state routeId waitsFor }
}";
const READ: &str = "query($id: ID!) {
    hostingRouteRequest(id: $id) { id state routeId waitsFor name deviceId publishedPort }
}";

fn proposal() -> Value {
    json!({ "input": { "name": "photos.apps.example.net", "applicationId": APP,
        "deviceId": DEVICE, "publishedPort": 3000 }})
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h109_only_dedicated_grant_reaches_private_target_validation(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let plain = key(&hub, &login, "ordinary", &[]).await;
    let installer = key(&hub, &login, "catalogue", &["HOSTING_REQUEST"]).await;
    let requester = key(&hub, &login, "routes", &["HOSTING_ROUTE_REQUEST"]).await;

    for unrelated in [&plain, &installer] {
        let refusal = hub.post(Some(unrelated), PREPARE, proposal()).await;
        assert_eq!(error(&refusal), "FORBIDDEN", "{refusal}");
    }
    let mut public = proposal();
    public["input"]["access"] = json!("PUBLIC");
    let refusal = hub.post(Some(&requester), PREPARE, public).await;
    assert_eq!(error(&refusal), "FORBIDDEN", "{refusal}");

    let mut port = proposal();
    port["input"]["publishedPort"] = json!(2375);
    let refusal = hub.post(Some(&requester), PREPARE, port).await;
    assert_eq!(error(&refusal), "VALIDATION", "{refusal}");

    let no_inventory = hub.post(Some(&requester), PREPARE, proposal()).await;
    assert_eq!(error(&no_inventory), "UNAVAILABLE", "{no_inventory}");
    assert!(
        sqlx::query_scalar::<_, i64>("select count(*) from hosting.route_requests")
            .fetch_one(&pool)
            .await
            .unwrap()
            == 0
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h109_receipt_is_exact_credential_scoped_and_expired_or_revoked(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let origin = key(&hub, &login, "origin", &["HOSTING_ROUTE_REQUEST"]).await;
    let sibling = key(&hub, &login, "sibling", &["HOSTING_ROUTE_REQUEST"]).await;
    let (id, requester) = seeded_request(&pool).await;
    let vars = json!({ "id": id });
    let answer = hub.post(Some(&origin), READ, vars.clone()).await;
    assert_eq!(
        answer["data"]["hostingRouteRequest"]["state"], "PENDING_REVIEW",
        "{answer}"
    );
    assert_eq!(answer["data"]["hostingRouteRequest"]["publishedPort"], 3000);
    assert!(answer["data"]["hostingRouteRequest"]["routeId"].is_null());
    assert_eq!(
        hub.post(Some(&sibling), READ, vars.clone()).await,
        hub.post(Some(&sibling), READ, json!({ "id": Uuid::nil() }))
            .await
    );
    let review = "query($id: ID!) { hostingRouteReview(id: $id) { id } }";
    let refusal = hub.post(Some(&login), review, vars.clone()).await;
    assert_eq!(error(&refusal), "FORBIDDEN");
    let refusal = hub.post(Some(&origin), review, vars.clone()).await;
    assert_eq!(error(&refusal), "FORBIDDEN");

    let expired = Hub::new(&pool, start() + TimeDelta::minutes(30));
    let answer = expired.post(Some(&origin), READ, vars.clone()).await;
    assert_eq!(
        answer["data"]["hostingRouteRequest"]["state"], "EXPIRED",
        "{answer}"
    );
    sqlx::query("delete from access.api_tokens where id = $1")
        .bind(requester)
        .execute(&pool)
        .await
        .unwrap();
    let answer = hub.post(Some(&origin), READ, vars.clone()).await;
    assert_eq!(error(&answer), "UNAUTHENTICATED", "{answer}");
    assert!(hub.post(Some(&sibling), READ, vars).await["data"]["hostingRouteRequest"].is_null());
}

async fn seeded_request(pool: &PgPool) -> (Uuid, Uuid) {
    let id = Uuid::now_v7();
    let intent = json!({
        "name": "photos.apps.example.net", "application": APP, "device": DEVICE,
        "device_name": "atlas", "device_revision": start(), "port": 3000, "same_site": false,
        "observation": { "container_id": "a".repeat(64), "bindings": ["0.0.0.0"], "target_ip": "10.10.0.21" }
    });
    let requester = sqlx::query_scalar(
        "insert into hosting.route_requests
            (id, operator_id, requester_id, intent, revision, created_at, expires_at)
         select $1, operator_id, id, $2, 1, $3, $4 from access.api_tokens where name = 'origin'
         returning requester_id",
    )
    .bind(id)
    .bind(intent)
    .bind(start())
    .bind(start() + TimeDelta::minutes(30))
    .fetch_one(pool)
    .await
    .unwrap();
    (id, requester)
}
