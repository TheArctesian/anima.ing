use axum::{
    Router,
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use daemon_core::device_key::HEADER;
use serde_json::json;

use super::*;

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn each_managed_poll_accepts_only_its_own_request_format(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = keyed(&pool, pve(), now, 39).await;
    let router = daemon_router_within(
        pool,
        Bus::new(16),
        Arc::new(FixedClock(now)),
        Deadlines::HUB,
    );
    let code = json!({"device": pve(), "workspaces": [], "reports": []});
    let server_poll = json!({"poll": code, "servers": []});
    let workspace = json!({"device": pve(), "ready": true, "report": null});

    let capacity = json!({"device": pve(), "ready": true, "report": null,
        "capacity": {"storageBytes": 0, "memoryBytes": 0, "cpuMillis": 0, "tasks": 0}});

    for (path, accepted, refused) in [
        ("/daemon/v1/code/poll", &code, &server_poll),
        ("/daemon/v2/code/poll", &server_poll, &code),
        ("/daemon/v1/workspaces/poll", &workspace, &capacity),
        ("/daemon/v2/workspaces/poll", &capacity, &workspace),
    ] {
        let (status, body) = poll(&router, path, (&token, now), accepted).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(
            body,
            json!({"command": null, "valid_until": null, "acknowledged": []})
        );
        let (status, body) = poll(&router, path, (&token, now), refused).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{path}");
        assert_eq!(body, json!({"error": "MALFORMED"}));
    }
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn a_listener_is_bound_to_one_ready_generation_and_legacy_poll_clears_it(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = keyed(&pool, pve(), now, 39).await;
    let router = daemon_router_within(
        pool.clone(),
        Bus::new(16),
        Arc::new(FixedClock(now)),
        Deadlines::HUB,
    );
    let workspace = uuid::Uuid::from_u128(7);
    let inventory = json!({
        "device": pve(), "reports": [],
        "workspaces": [{"workspace": workspace, "generation": 7, "ready": true}]
    });
    let v2 = "/daemon/v2/code/poll";
    let mut observed = json!({
        "poll": inventory,
        "servers": [{"workspace": workspace, "generation": 7, "ports": [3000]}]
    });
    assert_eq!(
        poll(&router, v2, (&token, now), &observed).await.0,
        StatusCode::OK
    );
    assert_eq!(stored_ports(&pool, workspace).await, [3000]);

    observed["servers"][0]["generation"] = json!(6);
    assert_eq!(
        poll(&router, v2, (&token, now), &observed).await.0,
        StatusCode::BAD_REQUEST
    );
    assert_eq!(stored_ports(&pool, workspace).await, [3000]);

    let legacy = poll(&router, "/daemon/v1/code/poll", (&token, now), &inventory).await;
    assert_eq!(legacy.0, StatusCode::OK);
    assert_eq!(stored_ports(&pool, workspace).await, Vec::<i32>::new());
}

async fn stored_ports(pool: &PgPool, workspace: uuid::Uuid) -> Vec<i32> {
    sqlx::query_scalar(
        "SELECT listening_ports FROM agent_threads.workspaces WHERE device_id=$1 AND workspace=$2",
    )
    .bind(pve())
    .bind(workspace)
    .fetch_one(pool)
    .await
    .unwrap()
}

pub(super) async fn poll(
    router: &Router,
    path: &str,
    (keyed, now): (&Keyed, DateTime<Utc>),
    body: &Value,
) -> (StatusCode, Value) {
    let body = body.to_string();
    let mut request = Request::post(path)
        .header("content-type", "application/json")
        .header("authorization", format!("Bearer {}", keyed.token.expose()))
        .header(HEADER, keyed.header(path, body.as_bytes(), now))
        .body(Body::from(body))
        .unwrap();
    request
        .extensions_mut()
        .insert(ClientAddr("100.64.0.7".parse().unwrap()));
    let response = router.clone().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let bytes = to_bytes(body, 4096).await.unwrap();
    (parts.status, serde_json::from_slice(&bytes).unwrap())
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn enrolled_workspace_and_code_offers_fit_node_clocks_with_small_offsets(pool: PgPool) {
    let now = database_now(&pool).await;
    let token = keyed(&pool, pve(), now, 49).await;
    let workspace = uuid::Uuid::now_v7();
    let principal = uuid::Uuid::now_v7();
    let (lifecycle, code) = queued_actions(&pool, now, workspace, principal).await;
    let router = daemon_router_within(
        pool,
        Bus::new(16),
        Arc::new(FixedClock(now)),
        Deadlines::HUB,
    );
    let capacity = json!({"device": pve(), "ready": true, "report": null,
        "capacity": {"storageBytes": 1_073_741_824, "memoryBytes": 0, "cpuMillis": 0, "tasks": 0}});
    let inventory = json!({"poll": {"device": pve(), "reports": [],
        "workspaces": [{"workspace": workspace, "generation": 1, "ready": true}]}, "servers": []});
    for (path, request, expected) in [
        ("/daemon/v2/workspaces/poll", capacity, lifecycle),
        ("/daemon/v2/code/poll", inventory, code),
    ] {
        let (status, offer) = poll(&router, path, (&token, now), &request).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(offer["command"], expected);
        let deadline: DateTime<Utc> = serde_json::from_value(offer["valid_until"].clone()).unwrap();
        for offset in [-2, 2] {
            let node_now = now + TimeDelta::seconds(offset);
            let left = deadline - node_now;
            assert!(
                left > TimeDelta::zero() && left <= TimeDelta::seconds(15),
                "{path} refused by a node at offset {offset}s"
            );
        }
        assert!(
            deadline <= now + TimeDelta::seconds(15),
            "{path} offer expires within the delivery bound"
        );
    }
}

async fn queued_actions(
    pool: &PgPool,
    now: DateTime<Utc>,
    workspace: uuid::Uuid,
    principal: uuid::Uuid,
) -> (Value, Value) {
    let lifecycle = json!({"request": uuid::Uuid::now_v7(), "workspace": workspace,
        "principal": principal, "action": {"kind": "prepare", "storage_bytes": 1_073_741_824}});
    let code = json!({"request": uuid::Uuid::now_v7(), "workspace": workspace,
        "generation": 1, "principal": principal,
        "action": {"call": "stop", "thread": uuid::Uuid::now_v7()}});
    let expires = now + TimeDelta::minutes(5);
    sqlx::query("INSERT INTO agent_threads.workspace_owners(device_id,workspace,principal,created_at) VALUES($1,$2,$3,$4)")
        .bind(pve()).bind(workspace).bind(principal).bind(now).execute(pool).await.unwrap();
    sqlx::query("INSERT INTO agent_threads.workspace_requests(request,device_id,workspace,principal,payload,state,created_at,expires_at) VALUES($1,$2,$3,$4,$5,'queued',$6,$7)")
        .bind(uuid::Uuid::parse_str(lifecycle["request"].as_str().unwrap()).unwrap()).bind(pve())
        .bind(workspace).bind(principal).bind(&lifecycle).bind(now).bind(expires).execute(pool).await.unwrap();
    sqlx::query("INSERT INTO agent_threads.workspaces(device_id,workspace,generation,ready,enabled,seen_at) VALUES($1,$2,1,true,true,$3)")
        .bind(pve()).bind(workspace).bind(now).execute(pool).await.unwrap();
    sqlx::query("INSERT INTO agent_threads.commands(request,device_id,workspace,generation,principal,payload,state,created_at,expires_at) VALUES($1,$2,$3,1,$4,$5,'queued',$6,$7)")
        .bind(uuid::Uuid::parse_str(code["request"].as_str().unwrap()).unwrap()).bind(pve())
        .bind(workspace).bind(principal).bind(&code).bind(now).bind(expires).execute(pool).await.unwrap();
    (lifecycle, code)
}
