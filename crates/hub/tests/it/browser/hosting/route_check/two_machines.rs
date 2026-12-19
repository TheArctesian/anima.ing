//! H173: two applications on two machines under one H111 namespace, `apps.example.net`. No H117
//! connection or wildcard preview takes part. The test makes one synthetic H111 observation, of
//! one route: it changes only that route, and the removal of that route keeps the registered H109
//! route of the other machine. The second route is never approved or observed. The test seeds its
//! H109 receipt and the route, because these fixtures have no machine inventory for a real H109
//! approval. No test makes an outbound DNS read.

use std::sync::atomic::Ordering;

use serde_json::{Value, json};
use uuid::Uuid;

use super::{
    PREPARE, PgPool, ROUTE, TimeDelta, approve_and_observe, assert_proof, post, reviewing_route,
    start,
};

const MEDIA: &str = "0190a000-0000-7000-8005-000000000173";
const JELLYFIN: &str = "0190a000-0000-7000-8002-000000000006";
const REVIEW: &str =
    "query($id: ID!) { hostingRouteReview(id: $id) { state routeId deviceId waitsFor } }";
const REMOVE: &str = "mutation($id: ID!) { removeApplicationRoute(id: $id) }";

/// The private media route of a second application on a second machine, with the H109 receipt
/// that registered it.
async fn registered_media(pool: &PgPool) -> Uuid {
    let application = "0190a000-0000-7000-8009-000000000173";
    sqlx::query(
        "insert into routes.route(id, name, application_id, device_id, port, token, access, created_at)
         values ($1::uuid, 'media.apps.example.net', $2::uuid, $3::uuid, 8096, repeat('b', 64), 'private', $4)",
    )
    .bind(MEDIA)
    .bind(application)
    .bind(JELLYFIN)
    .bind(start())
    .execute(pool)
    .await
    .unwrap();
    let intent = json!({
        "name": "media.apps.example.net", "application": application, "device": JELLYFIN,
        "device_name": "jellyfin", "device_revision": start(), "port": 8096, "same_site": false,
        "observation": { "container_id": "b".repeat(64), "bindings": ["0.0.0.0"], "target_ip": "10.10.0.25" }
    });
    let request = Uuid::now_v7();
    sqlx::query(
        "insert into hosting.route_requests (id, operator_id, requester_id, intent, revision,
             route_id, approved_at, approved_by, created_at, expires_at)
         select $1, operator_id, id, $2, 1, $3::uuid, $4, operator_id, $4, $5
         from access.api_tokens order by created_at limit 1",
    )
    .bind(request)
    .bind(intent)
    .bind(MEDIA)
    .bind(start())
    .bind(start() + TimeDelta::minutes(30))
    .execute(pool)
    .await
    .unwrap();
    request
}

async fn media_route(pool: &PgPool) -> (String, i64, i32, bool, bool) {
    sqlx::query_as(
        "select proof, proof_generation, failed_reads, machine_consent, application_recorded
         from routes.route where id = $1::uuid",
    )
    .bind(MEDIA)
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn h173_one_observation_proves_only_its_route_and_removal_keeps_the_other_machine(
    pool: PgPool,
) {
    let review = reviewing_route(&pool).await;
    let request = registered_media(&pool).await;
    let untouched = ("waiting".to_owned(), 0, 0, false, false);
    assert_eq!(media_route(&pool).await, untouched);
    let headers = review.headers();
    let registered = json!({ "state": "REGISTERED", "routeId": MEDIA, "deviceId": JELLYFIN, "waitsFor": "PROOF" });
    let view = |answer: Value| answer["data"]["hostingRouteReview"].clone();
    let media_view = post(&review.router, &headers, REVIEW, json!({ "id": request })).await;
    assert_eq!(view(media_view.json()), registered);

    let checked = approve_and_observe(&pool, &review, false).await;
    assert_eq!(
        checked["data"]["approveHostingRouteCheck"]["state"], "CHECKED",
        "{checked}"
    );
    assert_proof(&pool, false).await;
    assert_eq!(review.dns.calls.load(Ordering::SeqCst), 1);
    assert_eq!(media_route(&pool).await, untouched);

    let auth = [("authorization", review.requester.as_str())];
    let prepared = post(&review.router, &auth, PREPARE, json!({ "id": MEDIA }))
        .await
        .json();
    let own = &prepared["data"]["prepareHostingRouteCheck"];
    assert_eq!(own["routeId"], MEDIA, "{prepared}");
    assert_eq!(own["deviceId"], JELLYFIN);
    assert_eq!(own["blocker"], "OPERATOR_APPROVAL_REQUIRED");
    assert_ne!(own["id"], review.approval["input"]["id"]);

    let removed = post(&review.router, &headers, REMOVE, json!({ "id": ROUTE }))
        .await
        .json();
    assert_eq!(
        removed["data"]["removeApplicationRoute"], ROUTE,
        "{removed}"
    );
    let names: Vec<String> = sqlx::query_scalar("select name from routes.route order by name")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(names, ["media.apps.example.net"]);
    assert_eq!(media_route(&pool).await, untouched);
    let media_view = post(&review.router, &headers, REVIEW, json!({ "id": request })).await;
    assert_eq!(view(media_view.json()), registered);
    assert_eq!(review.dns.calls.load(Ordering::SeqCst), 1);
}
