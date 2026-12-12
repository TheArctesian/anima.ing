//! H92 through disposable PostgreSQL, a signed fake producer and the real HTTP operator route.
#![allow(
    clippy::large_stack_arrays,
    reason = "the SQLx test attribute generates the disposable test allocation"
)]

mod authority;

use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::daemon::{
    harness::{Daemons, PERMITTED, PVE_01},
    signer::Unsigned,
};
use crate::hub::start;

const GQL_START: &str = "mutation($device:ID!, $container:ID!, $request:ID!, $tail:Int!) {
    startContainerFollow(deviceId:$device, containerId:$container, requestId:$request, tail:$tail) {
      followId state expiresAt
    }
}";
const GQL_PAGE: &str = include_str!("../../../src/routing/graphql/container-follow.graphql");
const GQL_STOP: &str = "mutation($id:ID!) { stopContainerFollow(followId:$id) { state reason } }";
const CANARY: &str = "H92-SYNTHETIC-OPERATOR-LINE";

async fn expire_daemon_soon(hub: &Daemons, pool: &PgPool) {
    use anima_hub::clock::Clock as _;
    sqlx::query("UPDATE metrics.daemons SET expires_at = $2 WHERE device_id::text = $1")
        .bind(PVE_01)
        .bind(hub.clock.now() + TimeDelta::seconds(1))
        .execute(pool)
        .await
        .unwrap();
}

async fn wait_for_lock(pool: &PgPool, sql: &str) {
    tokio::time::timeout(std::time::Duration::from_secs(2), async {
        loop {
            if sqlx::query_scalar::<_, bool>(sql)
                .fetch_one(pool)
                .await
                .unwrap()
            {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("the request reached the deliberate lock");
}

async fn work_post(
    hub: &Daemons,
    (route, token): (&str, &str),
    body: &str,
    signed: bool,
) -> (StatusCode, Value) {
    let mut request = Request::post(format!("/work/v1/{route}"))
        .header(header::AUTHORIZATION, format!("Bearer {token}"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_owned()))
        .unwrap();
    if !signed {
        request.extensions_mut().insert(Unsigned);
    }
    let (status, text) = hub.send(request, PERMITTED).await;
    (status, serde_json::from_str(&text).unwrap_or_default())
}

async fn started(hub: &Daemons) -> (Value, Value) {
    let variables = json!({
        "device": PVE_01, "container": "a".repeat(64), "request": Uuid::new_v4(), "tail": 0,
    });
    let response = hub.operate(GQL_START, variables.clone()).await;
    assert!(response.get("errors").is_none(), "{response}");
    (variables, response["data"]["startContainerFollow"].clone())
}

async fn claim(hub: &Daemons, daemon: &str) -> Value {
    let claim = json!({
        "device": PVE_01, "os": "linux", "architecture": "x86_64", "switch": "off",
        "applications": "on", "types": ["container_follow"], "kinds": ["host"],
        "free": { "memoryBytes": 0, "diskBytes": 0, "slots": 0 }, "holds": [],
        "containerFollowV1": true,
    });
    let (status, answer) = work_post(hub, ("claim", daemon), &claim.to_string(), true).await;
    assert_eq!(status, StatusCode::OK, "{answer}");
    answer
}

fn chunk(id: &Value) -> Value {
    json!({
        "id": id, "attempt": 1, "state": "running", "containerFollowV1": {
            "firstSequence": 1, "entries": [{"text": CANARY, "cut": false}, {"text": CANARY, "cut": false}],
        },
    })
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h92_signed_follow_keeps_raw_bytes_in_the_exact_operator_post(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let (variables, receipt) = started(&hub).await;
    let replay = hub.operate(GQL_START, variables.clone()).await;
    assert_eq!(replay["data"]["startContainerFollow"], receipt);
    let follow_id = &receipt["followId"];
    let offer = claim(&hub, &daemon).await;
    assert_eq!(offer["id"], *follow_id);
    assert_eq!(offer["attempt"], 1);
    assert_eq!(offer["type"], "container_follow");

    let body = chunk(follow_id).to_string();
    let unsigned = work_post(&hub, ("report", &daemon), &body, false).await;
    assert_eq!(unsigned.0, StatusCode::UNAUTHORIZED);
    let duplicate = body.replacen("\"attempt\":1", "\"attempt\":1,\"attempt\":1", 1);
    let invalid = work_post(&hub, ("report", &daemon), &duplicate, true).await;
    assert_eq!(invalid.1["error"], "MALFORMED");
    let (status, first) = work_post(&hub, ("report", &daemon), &body, true).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(first["nextSourceSequence"], 3);
    let (_, replay) = work_post(&hub, ("report", &daemon), &body, true).await;
    assert_eq!(replay["nextSourceSequence"], 3);
    assert!(!replay.to_string().contains(CANARY));

    let variables = json!({"followId": follow_id});
    let request = Request::post("/graphql")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {}", hub.operator))
        .body(Body::from(
            json!({"query": GQL_PAGE, "variables": variables}).to_string(),
        ))
        .unwrap();
    let page = hub.answer(request, PERMITTED).await;
    assert_eq!(page.headers()[header::CACHE_CONTROL], "private, no-store");
    let bytes = axum::body::to_bytes(page.into_body(), 128 * 1024)
        .await
        .unwrap();
    let page: Value = serde_json::from_slice(&bytes).unwrap();
    let page = &page["data"]["pageContainerFollow"];
    assert_eq!(page["entries"][0]["text"], CANARY);
    assert_eq!(page["entries"][0]["sequence"], "1");
    assert_eq!(page["entries"][1]["sequence"], "2");
    let aliased = hub
        .operate(&GQL_PAGE.replace("text", "alias: text"), variables.clone())
        .await;
    assert_eq!(aliased["errors"][0]["extensions"]["code"], "FORBIDDEN");
    assert!(!aliased.to_string().contains(CANARY));
    let alternate = hub.sign_in().await;
    // Neither a revoked original receipt nor the alternate session may read an earlier page.
    let denied = hub
        .graphql(Some(&alternate), GQL_PAGE, variables.clone())
        .await;
    assert!(!denied.to_string().contains(CANARY));

    assert_metadata_only(&hub, &pool, follow_id, page["nextCursor"].as_str().unwrap()).await;
}

async fn assert_metadata_only(hub: &Daemons, pool: &PgPool, follow_id: &Value, cursor: &str) {
    let generic: Vec<String> =
        sqlx::query_scalar("SELECT row_to_json(row)::text FROM jobs.container_follows row")
            .fetch_all(pool)
            .await
            .unwrap();
    assert_eq!(generic.len(), 1);
    assert!(!generic[0].contains(CANARY));
    assert!(!generic[0].contains(cursor));
    let generic_job = hub
        .operate(
            "query($id: ID!) { job(id:$id) { job { id } log } }",
            json!({ "id": follow_id }),
        )
        .await;
    assert!(generic_job.get("errors").is_none(), "{generic_job}");
    assert!(generic_job["data"]["job"].is_null());
    let audit: Vec<String> = sqlx::query_scalar(
        "SELECT change::text FROM events.audit_log WHERE change->>'operation' = 'container_follow'",
    )
    .fetch_all(pool)
    .await
    .unwrap();
    assert_eq!(audit.len(), 1);
    assert!(!audit[0].contains(CANARY));
    assert!(!audit[0].contains(cursor));
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h92_stop_and_expiry_refuse_previous_holder_chunks(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let (_, receipt) = started(&hub).await;
    let id = &receipt["followId"];
    claim(&hub, &daemon).await;
    let body = chunk(id).to_string();
    assert_eq!(
        work_post(&hub, ("report", &daemon), &body, true).await.0,
        StatusCode::OK
    );
    let stopped = hub.operate(GQL_STOP, json!({"id": id})).await;
    assert_eq!(stopped["data"]["stopContainerFollow"]["reason"], "STOPPED");
    let (_, old) = work_post(&hub, ("report", &daemon), &body, true).await;
    assert_eq!(old["error"], "NOT_HOLDER");
    let page = hub.operate(GQL_PAGE, json!({"followId": id})).await;
    assert!(!page.to_string().contains(CANARY));

    let (_, second) = started(&hub).await;
    let id = &second["followId"];
    claim(&hub, &daemon).await;
    hub.clock.advance(TimeDelta::seconds(21));
    let page = hub.operate(GQL_PAGE, json!({"followId": id})).await;
    assert_eq!(
        page["data"]["pageContainerFollow"]["receipt"]["reason"],
        "EXPIRED"
    );
    assert!(!page.to_string().contains(CANARY));
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h92_page_checks_expiry_after_the_last_receipt_lock(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    let daemon = hub.token_for(PVE_01).await;
    let (_, receipt) = started(&hub).await;
    let id = &receipt["followId"];
    claim(&hub, &daemon).await;
    assert_eq!(
        work_post(&hub, ("report", &daemon), &chunk(id).to_string(), true)
            .await
            .0,
        StatusCode::OK
    );
    expire_daemon_soon(&hub, &pool).await;
    let mut locked = pool.begin().await.unwrap();
    sqlx::query("SELECT id FROM jobs.container_follows WHERE id::text = $1 FOR UPDATE")
        .bind(id.as_str().unwrap())
        .execute(&mut *locked)
        .await
        .unwrap();
    let reader = hub.clone();
    let variables = json!({"followId": id});
    let page = tokio::spawn(async move { reader.operate(GQL_PAGE, variables).await });
    wait_for_lock(
        &pool,
        "SELECT EXISTS(SELECT 1 FROM pg_stat_activity WHERE wait_event_type = 'Lock'
        AND query LIKE '%requester_id = $1 AND id = $2 FOR SHARE%')",
    )
    .await;
    hub.clock.advance(TimeDelta::seconds(2));
    locked.commit().await.unwrap();
    let page = page.await.unwrap();
    assert!(page["data"]["pageContainerFollow"].is_null(), "{page}");
    assert!(!page.to_string().contains(CANARY));
}

#[sqlx::test(
    migrations = "./migrations",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn h92_start_expiry_while_inserting_cannot_leave_a_receipt(pool: PgPool) {
    let hub = Daemons::served(&pool, start()).await;
    hub.token_for(PVE_01).await;
    expire_daemon_soon(&hub, &pool).await;
    sqlx::raw_sql(
        "CREATE FUNCTION jobs.h92_delay_insert() RETURNS trigger LANGUAGE plpgsql AS $$
        BEGIN PERFORM pg_advisory_xact_lock(9200); RETURN NEW; END $$;
        CREATE TRIGGER h92_delay_insert BEFORE INSERT ON jobs.container_follows
        FOR EACH ROW EXECUTE FUNCTION jobs.h92_delay_insert()",
    )
    .execute(&pool)
    .await
    .unwrap();
    let mut gate = pool.begin().await.unwrap();
    sqlx::query("SELECT pg_advisory_xact_lock(9200)")
        .execute(&mut *gate)
        .await
        .unwrap();
    let reader = hub.clone();
    let variables = json!({
        "device": PVE_01, "container": "a".repeat(64), "request": Uuid::new_v4(), "tail": 0,
    });
    let start = tokio::spawn(async move { reader.operate(GQL_START, variables).await });
    wait_for_lock(
        &pool,
        "SELECT EXISTS(SELECT 1 FROM pg_locks WHERE locktype = 'advisory'
         AND NOT granted AND objid = 9200)",
    )
    .await;
    hub.clock.advance(TimeDelta::seconds(2));
    gate.commit().await.unwrap();
    let result = start.await.unwrap();
    assert_eq!(result["errors"][0]["extensions"]["code"], "UNAVAILABLE");
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM jobs.container_follows")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 0);
}
