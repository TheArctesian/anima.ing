//! Cold requests share the same load and fixed validation probe.
use super::super::{copies, model};
use super::{PVE_01, Work, cleanup, finish, loaded, model_claim, state};
use crate::{daemon::harness::Daemons, hub::start};
use chrono::TimeDelta;
use serde_json::{Value, json};

async fn poll(hub: &Daemons, key: &str) -> Value {
    let r=hub.graphql(Some(key),"mutation { routeModelRequest(model:\"qwen3:8b-q4_k_m\",wait:120){code copy server load} }",json!({})).await;
    assert!(r["errors"].is_null(), "{r}");
    r["data"]["routeModelRequest"].clone()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn automatic_serving_waits_for_the_runtime_probe(pool: sqlx::PgPool) {
    copies::seed_library(&pool).await;
    let work = Work::new(&pool).await;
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
    let hub = Daemons::served(&pool, start()).await;
    let issued = hub
        .operate(
            "mutation($device:ID!){issueModelAddressCredential(device:$device){value}}",
            json!({"device":PVE_01}),
        )
        .await;
    let key = issued["data"]["issueModelAddressCredential"]["value"]
        .as_str()
        .unwrap();
    let ready = || poll(&hub, key);
    let (a, b) = tokio::join!(ready(), ready());
    assert_eq!(a["load"], "loading", "{a}");
    assert_eq!(a, b);
    finish(&work, &token, "model_report", &state()).await;
    hub.clock.advance(TimeDelta::seconds(1));
    work.daemons.clock.advance(TimeDelta::seconds(1));
    let (a, b) = tokio::join!(ready(), ready());
    assert_eq!(a["load"], "loading", "{a}");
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
}
