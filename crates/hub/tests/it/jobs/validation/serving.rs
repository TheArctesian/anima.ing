//! Cold requests share the same load and fixed validation probe.
use super::super::{copies, model};
use super::{PVE_01, Work, cleanup, finish, loaded, model_claim, state};
use crate::{daemon::harness::Daemons, hub::start};
use chrono::TimeDelta;
use serde_json::{Value, json};

async fn poll(hub: &Daemons, key: &str) -> Value {
    let r=hub.graphql(Some(key),"mutation { routeModelRequest(model:\"qwen3:8b-q4_k_m\",wait:120){code copy server load step engine} }",json!({})).await;
    assert!(r["errors"].is_null(), "{r}");
    r["data"]["routeModelRequest"].clone()
}

async fn cold(pool: &sqlx::PgPool) -> (Work, String, Daemons, String, Value) {
    copies::seed_library(pool).await;
    let work = Work::new(pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    work.claim(&token, &model_claim(&json!([]))).await;
    model::hardware(&work).await;
    let pulled = copies::pull(&work, "qwen3:8b-q4_k_m").await;
    let copy = &pulled["data"]["pullModel"]["id"];
    finish(
        &work,
        &token,
        "model_pull",
        &copies::done(copy, "downloaded"),
    )
    .await;
    let hub = Daemons::served(pool, start()).await;
    let issued = hub
        .operate(
            "mutation($device:ID!){issueModelAddressCredential(device:$device){value}}",
            json!({"device":PVE_01}),
        )
        .await;
    let key = issued["data"]["issueModelAddressCredential"]["value"]
        .as_str()
        .unwrap();
    (work, token, hub, key.to_owned(), copy.clone())
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn automatic_serving_waits_for_the_runtime_probe(pool: sqlx::PgPool) {
    let (work, token, hub, key, copy) = cold(&pool).await;
    let copy = &copy;
    let key = key.as_str();
    let ready = || poll(&hub, key);
    let (a, b) = tokio::join!(ready(), ready());
    assert_eq!(a["load"], "loading", "{a}");
    assert_eq!(a["step"], "report");
    assert_eq!(a, b);
    finish(&work, &token, "model_report", &state()).await;
    hub.clock.advance(TimeDelta::seconds(1));
    work.daemons.clock.advance(TimeDelta::seconds(1));
    let (a, b) = tokio::join!(ready(), ready());
    assert_eq!(a["load"], "loading", "{a}");
    assert_eq!(a["step"], "load");
    assert_eq!(a, b);
    let last =
        json!({"result":{"outcome":"succeeded","seconds":1,"cause":null,"cleanup":cleanup()}});
    let item = finish(&work, &token, "model_load", &last).await;
    assert_eq!(item["parameters"]["automaticShare"], 100);
    assert_eq!(item["parameters"]["copy"], *copy);
    assert_eq!(item["actor"], "Hub");
    assert_eq!(ready().await["load"], "loading");
    let mut report = loaded(copy, "ready", "b8100");
    report["result"]["model"]["servers"][0]["server"] = json!(PVE_01);
    finish(&work, &token, "model_report", &report).await;
    let first = ready().await;
    assert_eq!(first["load"], "loading", "{first}");
    assert_eq!(first["step"], "validate");
    assert!(first["server"].is_null());
    assert_eq!(ready().await, first);
    let probe = finish(
        &work,
        &token,
        "model_measure",
        &copies::done(copy, "validated"),
    )
    .await;
    assert_eq!(probe["parameters"]["probe"], "text_short");
    let route = ready().await;
    assert_eq!(route["load"], "ready", "{route}");
    assert_eq!(route["server"], PVE_01);
    assert_eq!(route["engine"], "llama.cpp");
}

async fn loading(hub: &Daemons, key: &str, waiter: &str) -> Value {
    let q = r#"mutation($waiter:ID!) {
        routeModelRequest(model:"qwen3:8b-q4_k_m",wait:120, waiter:$waiter){loadJob node{name}}
    }"#;
    let result = hub.graphql(Some(key), q, json!({"waiter":waiter})).await;
    assert!(result["errors"].is_null(), "{result}");
    let route = &result["data"]["routeModelRequest"];
    assert!(route["node"]["name"].is_string());
    route["loadJob"].clone()
}

async fn cancel(hub: &Daemons, key: &str, copy: &Value, pair: (&Value, &str)) {
    let q = "mutation($copy:ID!,$job:ID!,$waiter:ID!){stopModelLoad(copy:$copy,loadJob:$job,waiter:$waiter)}";
    let args = json!({"copy":copy, "job":pair.0, "waiter":pair.1});
    let result = hub.graphql(Some(key), q, args).await;
    assert_eq!(result["data"]["stopModelLoad"], true, "{result}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn rtr_039_only_last_waiter_can_cancel_its_own_pending_load(pool: sqlx::PgPool) {
    let (work, token, hub, key, copy) = cold(&pool).await;
    assert_eq!(poll(&hub, &key).await["load"], "loading");
    finish(&work, &token, "model_report", &state()).await;
    hub.clock.advance(TimeDelta::seconds(1));
    work.daemons.clock.advance(TimeDelta::seconds(1));
    let a = "0192f6aa-0000-7000-8000-000000000021";
    let b = "0192f6aa-0000-7000-8000-000000000022";
    let first = loading(&hub, &key, a).await;
    assert!(first.is_string());
    assert_eq!(loading(&hub, &key, b).await, first);
    cancel(&hub, &key, &copy, (&first, a)).await;
    cancel(&hub, &key, &copy, (&first, a)).await;
    assert_eq!(loading(&hub, &key, b).await, first);
    cancel(&hub, &key, &copy, (&first, b)).await;
    hub.clock.advance(TimeDelta::seconds(1));
    let next = loading(&hub, &key, a).await;
    assert!(next.is_string());
    assert_ne!(first, next);
    cancel(&hub, &key, &copy, (&first, a)).await;
    assert_eq!(loading(&hub, &key, a).await, next);
    let (_, job) = work.claim(&token, &model_claim(&json!([]))).await;
    assert_eq!(job["type"], "model_load");
    cancel(&hub, &key, &copy, (&next, a)).await;
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM jobs.jobs WHERE work_type='model_unload' AND parameters->>'copy'=$1",
    )
    .bind(copy.as_str().unwrap())
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(count, 1);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn rtr_039_an_older_caller_keeps_its_shared_load(pool: sqlx::PgPool) {
    let (work, token, hub, key, copy) = cold(&pool).await;
    assert_eq!(poll(&hub, &key).await["step"], "report");
    finish(&work, &token, "model_report", &state()).await;
    hub.clock.advance(TimeDelta::seconds(1));
    let caller = "0192f6aa-0000-7000-8000-000000000024";
    let job = loading(&hub, &key, caller).await;
    assert!(job.is_string());
    // The untracked caller can never report that it is finished waiting.
    assert_eq!(poll(&hub, &key).await["step"], "load");
    cancel(&hub, &key, &copy, (&job, caller)).await;
    assert_eq!(loading(&hub, &key, caller).await, job);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn rtr_039_a_pin_requested_while_loading_prevents_cancellation(pool: sqlx::PgPool) {
    let (work, token, hub, key, copy) = cold(&pool).await;
    assert_eq!(poll(&hub, &key).await["step"], "report");
    finish(&work, &token, "model_report", &state()).await;
    hub.clock.advance(TimeDelta::seconds(1));
    let caller = "0192f6aa-0000-7000-8000-000000000024";
    let job = loading(&hub, &key, caller).await;
    assert!(job.is_string());
    let pin = hub
        .operate(
            "mutation($id: ID!) { keepModelCopy(id: $id, keep: { pinned:true, idleSeconds:600 }) }",
            json!({"id":copy}),
        )
        .await;
    assert!(pin["data"]["keepModelCopy"].is_string(), "{pin}");
    cancel(&hub, &key, &copy, (&job, caller)).await;
    assert_eq!(loading(&hub, &key, caller).await, job);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn rtc_007_worker_needs_its_own_probe_and_cannot_validate_a_router(pool: sqlx::PgPool) {
    let (work, token, hub, key, copy) = cold(&pool).await;
    let mut report = loaded(&copy, "ready", "b13146");
    report["result"]["model"]["servers"][0]["server"] = json!(PVE_01);
    let mut worker = report.clone();
    worker["result"]["model"]["servers"][0]["models"][0]["engine"] = json!("rustingstrata-1.8.5");
    report_server(&hub, &work, &token, &worker).await;
    let pending = poll(&hub, &key).await;
    assert_eq!(pending["step"], "validate", "{pending}");
    assert!(pending["engine"].is_null());
    finish(
        &work,
        &token,
        "model_measure",
        &copies::done(&copy, "validated"),
    )
    .await;
    let ready = poll(&hub, &key).await;
    assert_eq!(ready["engine"], "rustingstrata", "{ready}");
    assert_eq!(ready["server"], PVE_01);
    hub.clock.advance(TimeDelta::seconds(16));
    work.daemons.clock.advance(TimeDelta::seconds(16));
    report_server(&hub, &work, &token, &report).await;
    let pending = poll(&hub, &key).await;
    assert_eq!(pending["step"], "validate", "{pending}");
    assert!(pending["server"].is_null());
    finish(
        &work,
        &token,
        "model_measure",
        &copies::done(&copy, "validated"),
    )
    .await;
    assert_eq!(poll(&hub, &key).await["engine"], "llama.cpp");
    hub.clock.advance(TimeDelta::seconds(16));
    work.daemons.clock.advance(TimeDelta::seconds(16));
    // The active worker now holds the copy under a different router ID.
    worker["result"]["model"]["servers"][0]["server"] = json!(super::SERVER);
    report_server(&hub, &work, &token, &worker).await;
    let pending = poll(&hub, &key).await;
    assert_eq!(pending["step"], "validate", "{pending}");
    assert!(pending["server"].is_null());
}

// The served Hub holds the current operator session. The device reports
// using its original token and signer from Work.
async fn report_server(hub: &Daemons, work: &Work, token: &str, report: &Value) {
    let job = hub.operate(super::FIND, json!({"deviceId":PVE_01})).await;
    assert!(job["errors"].is_null(), "{job}");
    finish(work, token, "model_report", report).await;
}
