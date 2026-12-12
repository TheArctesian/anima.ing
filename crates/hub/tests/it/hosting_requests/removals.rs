use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{DEVICE, error, key};
use crate::hub::{Hub, set_operator, start};

const APP: &str = "0190a000-0000-7000-8009-000000000001";
const PREPARE: &str = "mutation($input: HostingRouteRemovalInput!) {
    prepareHostingRouteRemoval(input: $input) { id revision state blocker reviewPath receipt { routeId } }
}";
const READ: &str = "query($id: ID!) {
    hostingRouteRemovalRequest(id: $id) { id state receipt { routeId removedAt } }
}";
const REVIEW: &str = "query($id: ID!) {
    hostingRouteRemovalReview(id: $id) { reviewDigest target { routeId name } }
}";

fn proposal(route: Uuid) -> Value {
    json!({ "input": { "routeId": route, "expectedName": " PHOTOS.apps.example.net. ",
        "applicationId": APP, "deviceId": DEVICE } })
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn h113_key_prepare_is_blind_and_receipt_requires_the_exact_live_write_grant(pool: PgPool) {
    set_operator(&pool).await;
    let hub = Hub::new(&pool, start());
    let login = hub.token().await;
    let plain = key(&hub, &login, "ordinary", &[]).await;
    let route_add = key(&hub, &login, "route-add", &["HOSTING_ROUTE_REQUEST"]).await;
    let catalogue = key(&hub, &login, "catalogue", &["HOSTING_REQUEST"]).await;
    let origin = key(
        &hub,
        &login,
        "route-removal",
        &["HOSTING_ROUTE_REMOVAL_REQUEST"],
    )
    .await;
    let sibling = key(
        &hub,
        &login,
        "same-owner",
        &["HOSTING_ROUTE_REMOVAL_REQUEST"],
    )
    .await;
    let read_only = key(&hub, &login, "read-only", &[]).await;
    sqlx::query("update access.api_tokens set scope = 'read' where name = 'read-only'")
        .execute(&pool)
        .await
        .unwrap();
    let builder = hub.post(
        Some(&login),
        "mutation { enrolBuilder(name: \"builder\", platform: { os: LINUX, arch: X86_64 }) { token } }",
        json!({}),
    ).await;
    let builder = builder["data"]["enrolBuilder"]["token"]
        .as_str()
        .expect("builder token")
        .to_owned();
    for unrelated in [plain, route_add, catalogue, read_only, builder] {
        let refusal = hub
            .post(Some(&unrelated), PREPARE, proposal(Uuid::now_v7()))
            .await;
        assert_eq!(error(&refusal), "FORBIDDEN", "{refusal}");
    }

    let missing_target = Uuid::now_v7();
    let result = hub
        .post(Some(&origin), PREPARE, proposal(missing_target))
        .await;
    let prepared = &result["data"]["prepareHostingRouteRemoval"];
    let id = prepared["id"]
        .as_str()
        .expect("missing target still produces an inert proposal");
    assert_eq!(
        prepared["reviewPath"],
        format!("/hosting/route-removals/{id}")
    );
    assert_eq!(prepared["state"], "PENDING_REVIEW");
    assert!(prepared["receipt"].is_null());
    assert!(!result.to_string().contains("photos.apps.example.net"));

    let stored: String = sqlx::query_scalar(
        "select expected_name from hosting.route_removal_requests where id = $1::text::uuid",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(stored, "photos.apps.example.net");

    let exact = json!({ "id": id });
    let own = hub.post(Some(&origin), READ, exact.clone()).await;
    assert_eq!(
        own["data"]["hostingRouteRemovalRequest"]["state"],
        "PENDING_REVIEW"
    );
    let foreign = hub.post(Some(&sibling), READ, exact.clone()).await;
    let missing = hub
        .post(Some(&sibling), READ, json!({ "id": Uuid::nil() }))
        .await;
    assert_eq!(foreign, missing);
    assert!(foreign["data"]["hostingRouteRemovalRequest"].is_null());
    for credential in [&origin, &login] {
        assert_eq!(
            error(&hub.post(Some(credential), REVIEW, exact.clone()).await),
            "FORBIDDEN"
        );
    }

    let expired_hub = Hub::new(&pool, start() + TimeDelta::minutes(30));
    let expired = expired_hub.post(Some(&origin), READ, exact.clone()).await;
    assert_eq!(
        expired["data"]["hostingRouteRemovalRequest"]["state"],
        "EXPIRED"
    );
    sqlx::query("delete from access.api_tokens where name = 'route-removal'")
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(
        error(&expired_hub.post(Some(&origin), READ, exact).await),
        "UNAUTHENTICATED"
    );
}
