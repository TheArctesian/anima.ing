//! A claim of the thread runner offers no regular work: its switch is always off and it holds no
//! job. It must not write the machine record, or it would turn off the stored "takes work" switch
//! (USE-004) that a start with no person present needs (OD-THR150 B).

use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::session_starts::ready;
use super::{PROJECT, post};
use crate::daemon::harness::PVE_01;

fn claim(switch: &str, threads: bool) -> Value {
    let mut body = json!({
        "device": PVE_01, "switch": switch, "types": [], "kinds": [], "os": "linux",
        "architecture": "x86_64", "free": {"slots": 1, "memoryBytes": 0, "diskBytes": 0}
    });
    if threads {
        body["threads"] = json!("on");
        body["types"] = json!(["agent_thread"]);
        body["kinds"] = json!(["person"]);
        body["threadTargets"] =
            json!([{"project": PROJECT, "folder": "/var/code/example", "program": "codex"}]);
    }
    body
}

async fn stored(pool: &PgPool) -> String {
    sqlx::query_scalar("SELECT switch FROM jobs.machines WHERE device_id = $1::uuid")
        .bind(PVE_01)
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn a_claim_of_the_thread_runner_keeps_the_stored_takes_work_switch(pool: PgPool) {
    let (daemons, token) = ready(&pool, "on").await;
    assert_eq!(stored(&pool).await, "on");

    let (status, _) = post(&daemons, &token, "/work/v1/claim", claim("off", true)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        stored(&pool).await,
        "on",
        "the runner's claim must not turn off takes work"
    );

    let (status, _) = post(&daemons, &token, "/work/v1/claim", claim("off", false)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(
        stored(&pool).await,
        "off",
        "the work runner's own claim still sets the switch"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn ordinary_work_does_not_withdraw_or_extend_a_code_offer(pool: PgPool) {
    let (daemons, token) = ready(&pool, "on").await;
    let read = || async {
        sqlx::query_as::<_, (bool, Value, chrono::DateTime<chrono::Utc>)>(
            "SELECT enabled, pairs, expires_at FROM agent_threads.start_offers WHERE device_id = $1::uuid",
        )
        .bind(PVE_01)
        .fetch_one(&pool)
        .await
        .unwrap()
    };
    let (status, _) = post(&daemons, &token, "/work/v1/claim", claim("off", true)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let original = read().await;
    assert!(original.0);
    assert_eq!(original.1, claim("off", true)["threadTargets"]);
    let (status, _) = post(&daemons, &token, "/work/v1/claim", claim("on", false)).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(read().await, original);
    let mut off = claim("off", false);
    off["threads"] = json!("off");
    let (status, _) = post(&daemons, &token, "/work/v1/claim", off).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let revoked = read().await;
    assert!(!revoked.0);
    assert_eq!(revoked.1, json!([]));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn model_ids_are_visible_only_for_a_fresh_explicit_offer(pool: PgPool) {
    let (hub, token) = ready(&pool, "on").await;
    let read = || async {
        let result = hub
            .operate(
                "query($id:ID!){ agentThreadLocalModels(device:$id) }",
                json!({"id":PVE_01}),
            )
            .await;
        result["data"]["agentThreadLocalModels"].clone()
    };
    assert_eq!(read().await, json!([]));
    let mut offer = claim("off", true);
    offer["threadModels"] = json!([
        "@ollama/fixture:7b",
        "@lmstudio/fixture",
        "@local/8080/org/model"
    ]);
    let route = "/work/v1/claim";
    assert_eq!(
        post(&hub, &token, route, offer.clone()).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(read().await, offer["threadModels"]);
    assert_eq!(
        post(&hub, &token, route, claim("off", true)).await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(read().await, json!([]));
    assert_eq!(
        post(&hub, &token, route, offer).await.0,
        StatusCode::NO_CONTENT
    );
    sqlx::query("UPDATE agent_threads.start_offers SET expires_at = clock_timestamp() WHERE device_id=$1::uuid")
        .bind(PVE_01).execute(&pool).await.unwrap();
    assert_eq!(read().await, json!([]));
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn personal_package_review_is_one_shot_and_bound_to_the_enrollment(pool: PgPool) {
    let (hub, token) = ready(&pool, "on").await;
    let catalog: Value = serde_json::from_str(daemon_core::agents::packages::NATIVE).unwrap();
    let id = &catalog["codex-linux-x64"]["sha256"];
    assert!(id.is_string());
    let approve = || async {
        let result = hub.operate(
            "mutation($device:ID!, $id:String!){installAgentThreadTool(device:$device,sha256:$id)}",
            json!({"device":PVE_01, "id":id})
        ).await;
        result["data"]["installAgentThreadTool"].clone()
    };
    assert_eq!(approve().await, false);
    let mut offer = claim("off", true);
    offer["threadTargets"] = json!([]);
    offer["missingTools"] = json!([id, "unknown"]);
    let announce = || post(&hub, &token, "/work/v1/claim", offer.clone());
    assert_eq!(announce().await.0, StatusCode::NO_CONTENT);
    let reply = hub
        .operate(
            "query($device:ID!){agentThreadTools(device:$device){name sha256}}",
            json!({"device":PVE_01}),
        )
        .await;
    assert_eq!(
        reply["data"]["agentThreadTools"],
        json!([{"name":"codex","sha256":id}])
    );
    assert_eq!(approve().await, true);
    assert_eq!(announce().await.1, json!({"installReviewedTool":id}));
    assert_eq!(announce().await.0, StatusCode::NO_CONTENT);
    assert_eq!(approve().await, true);
    sqlx::query("UPDATE metrics.daemons SET threshold_enrollment_generation=gen_random_uuid() WHERE device_id=$1::uuid")
        .bind(PVE_01).execute(&pool).await.unwrap();
    assert_eq!(announce().await.0, StatusCode::NO_CONTENT);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn native_profile_requires_a_current_source_and_the_claimed_runner(pool: PgPool) {
    use super::{LAUNCH, START, offer, start};
    use crate::daemon::harness::DOCKER_HOST;
    use crate::daemon::harness::{Daemons, pushing_now};
    super::session_starts::project(&pool).await;
    let hub = Daemons::routed(&pool, pushing_now(&pool).await, |pool, clock| {
        use anima_hub::fleet::{access, events::Bus};
        let bus = Bus::new(64);
        let edge = access::Edge::new(pool.clone(), bus.clone(), clock.clone());
        let parts = crate::hub::dependencies(pool, clock, bus);
        // A copy requires an online source. Model a completed poll so the fetch
        // and the next authenticated poll can reach the hub in either order.
        let device = uuid::Uuid::parse_str(DOCKER_HOST).unwrap().into();
        drop(
            parts
                .sign_in_copies
                .hold(device, tokio::time::Instant::now())
                .unwrap(),
        );
        anima_hub::all_routes(parts, edge)
    })
    .await;
    let token = hub.token_for(PVE_01).await;
    let other = hub.token_for(DOCKER_HOST).await;
    let mut advert = offer();
    advert["nativeProfile"] = json!(2);
    let claim = || post(&hub, &token, "/work/v1/claim", advert.clone());
    assert_eq!(claim().await.0, StatusCode::NO_CONTENT);
    let mut input = start(LAUNCH);
    input["input"]["sharedSource"] = json!(DOCKER_HOST);
    assert!(hub.operate(START, input.clone()).await["errors"].is_array());
    sqlx::query("WITH report AS (INSERT INTO bots.sign_in_reports VALUES($1::uuid,1,now()) RETURNING device_id)
        INSERT INTO bots.sign_in_sources SELECT device_id,'codex','signed_in','permitted' FROM report")
        .bind(DOCKER_HOST).execute(&pool).await.unwrap();
    let reply = hub.operate(START, input).await;
    assert_eq!(
        reply["data"]["startAgentThread"]["state"], "queued",
        "{reply}"
    );
    let (status, work) = claim().await;
    assert_eq!(status, StatusCode::OK, "{work}");
    assert_eq!(work["parameters"]["shared_source"], DOCKER_HOST);
    let route = "/work/v1/thread-profile";
    let check = json!({"launch":LAUNCH,"check":true});
    assert!(
        !post(&hub, &token, route, check.clone())
            .await
            .0
            .is_success()
    );
    copy_profile(&hub, &token, &other).await;
    assert!(
        !post(&hub, &other, route, check.clone())
            .await
            .0
            .is_success()
    );
    assert_eq!(
        post(&hub, &token, route, check.clone()).await.0,
        StatusCode::NO_CONTENT
    );
    assert!(
        !post(&hub, &token, route, json!({"launch":LAUNCH,"check":false}))
            .await
            .0
            .is_success()
    );
    sqlx::query("UPDATE bots.sign_in_sources SET copy='off'")
        .execute(&pool)
        .await
        .unwrap();
    assert!(!post(&hub, &token, route, check).await.0.is_success());
}

async fn copy_profile(hub: &crate::daemon::harness::Daemons, token: &str, other: &str) {
    use crate::daemon::harness::DOCKER_HOST;
    // K8 allows one held poll per source. The second poll's refusal tells us the
    // first is listening before the target asks for its single-use profile.
    let poll = || {
        post(
            hub,
            other,
            "/daemon/v1/sign-ins/requests",
            json!({"device":DOCKER_HOST}),
        )
    };
    let (first, second) = (poll(), poll());
    tokio::pin!(first, second);
    let (busy, held) = tokio::select! {
        reply = &mut first => (reply, second),
        reply = &mut second => (reply, first),
    };
    assert_eq!(busy.0, StatusCode::SERVICE_UNAVAILABLE);
    assert!(busy.1.as_object().is_some_and(|body| body.len() == 1
        && body.get("error").and_then(serde_json::Value::as_str) == Some("UNAVAILABLE")));
    let fetch = post(
        hub,
        token,
        "/work/v1/thread-profile",
        json!({"launch":super::LAUNCH,"check":false}),
    );
    let source = async {
        let (status, requests) = held.await;
        assert_eq!(status, StatusCode::OK);
        let request = &requests["requests"][0];
        assert_eq!(request["program"], "codex");
        let body = json!({"device":DOCKER_HOST,"request":request["request"],"program":"codex","state":"sent","signIn":"e30="});
        assert_eq!(
            post(hub, other, "/daemon/v1/sign-ins/copy", body).await.0,
            StatusCode::NO_CONTENT
        );
    };
    let (response, ()) = tokio::join!(fetch, source);
    assert_eq!(response.0, StatusCode::OK);
    assert!(
        response
            .1
            .as_object()
            .is_some_and(serde_json::Map::is_empty)
    );
}
