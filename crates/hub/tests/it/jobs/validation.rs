//! The validation of a copy and the list of the combinations through the hub's routes (task L1-8; K11 Sections 8
//! and 11; CMP-006, RTC-007, PULL-011): `validateModelCopy` puts a `model_measure` for the server that holds the
//! copy ready, the state of the copy follows its job, and `modelCombinations` lists the runtime that validated it.

mod endpoint;
mod model_evidence;
mod serving;
mod speech;

use axum::http::StatusCode;
use serde_json::{Value, json};

use super::copies::{copies, report};
use super::found::{FIND, adopted, cleanup, finish, key, state, use_found};
use super::{Work, model::model_claim};
use crate::daemon::harness::PVE_01;

const VALIDATE: &str = "mutation($id: ID!) { validateModelCopy(id: $id) { id state } }";
const COMBINATIONS: &str =
    "{ modelCombinations { copyId variant deviceName runtime version backend state
    validatedAt } }";
const OUTCOMES: &str = "{ modelCombinations { copyId deviceId state validatedAt }
    modelCopies { id state reason place { id } } }";
const SERVER: &str = "0192f6aa-0000-7000-8000-000000000001";

/// A `model_report` whose one server of `llama_server` holds `copy` in `load`, with the installed release `version`.
fn loaded(copy: &Value, load: &str, version: &str) -> Value {
    let mut loaded = state();
    let model = &mut loaded["result"]["model"];
    model["installed"] = json!([{ "runtime": "llama_server", "version": version, "backend": "cuda" },
        { "runtime": "ollama", "version": "0.12.6", "backend": null }]);
    model["servers"] = json!([{ "server": SERVER, "runtime": "llama_server", "state": "ready",
        "models": [{ "copy": copy, "state": load, "reservedBytes": 4096, "idleSeconds": 600,
            "pinned": false, "usedSecondsAgo": 0 }] }]);
    loaded
}

async fn model_report(work: &Work, token: &str, last: &Value) {
    work.daemons
        .operate(FIND, json!({ "deviceId": PVE_01 }))
        .await;
    finish(work, token, "model_report", last).await;
}

async fn validate(work: &Work, copy: &Value) -> Value {
    work.daemons.operate(VALIDATE, json!({ "id": copy })).await
}

async fn combinations(work: &Work) -> Value {
    let answer = work.daemons.operate(COMBINATIONS, json!({})).await;
    answer["data"]["modelCombinations"].clone()
}

/// A found copy that its machine has, `downloaded`.
async fn downloaded(work: &Work, token: &str) -> Value {
    work.claim(token, &model_claim(&json!([]))).await;
    super::model::hardware(work).await;
    model_report(work, token, &state()).await;
    let used = use_found(work, &key('a')).await;
    let copy = used["data"]["useFoundModel"]["id"].clone();
    finish(work, token, "copy_adopt", &adopted(&copy)).await;
    copy
}

/// Claims the `model_measure` and checks what it asks.
async fn measure(work: &Work, token: &str, copy: &Value) -> Value {
    let (status, item) = work.claim(token, &model_claim(&json!([]))).await;
    assert_eq!(status, StatusCode::OK, "{item}");
    assert_eq!(item["type"], "model_measure");
    assert_eq!(item["actor"], "User");
    assert_eq!(
        item["parameters"],
        json!({ "server": SERVER, "copy": copy, "probe": "text_short" })
    );
    for state in ["preparing", "running"] {
        let (status, body) = work.report(token, &report(&item, state, &json!({}))).await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    item
}

/// Ends the claimed item in `state` with `result`; a `done` passes through `finishing` (K10 Section 7).
async fn end(work: &Work, token: &str, (item, state, result): (&Value, &str, Value)) {
    if state == "done" {
        let (status, body) = work
            .report(token, &report(item, "finishing", &json!({})))
            .await;
        assert_eq!(status, StatusCode::OK, "{body}");
    }
    let (status, body) = work
        .report(token, &report(item, state, &json!({ "result": result })))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
}

fn refused_on_id(answer: &Value, words: &str) {
    assert_eq!(
        answer["errors"][0]["extensions"]["code"], "VALIDATION",
        "{answer}"
    );
    assert!(answer.to_string().contains(words), "{answer}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn cmp_006_a_validation_measures_the_loaded_copy_and_records_its_runtime(pool: sqlx::PgPool) {
    let work = Work::new(&pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    let copy = downloaded(&work, &token).await;
    refused_on_id(&validate(&work, &copy).await, "Load the copy first");
    model_report(&work, &token, &loaded(&copy, "loading", "b8100")).await;
    refused_on_id(&validate(&work, &copy).await, "Load the copy first");

    model_report(&work, &token, &loaded(&copy, "ready", "b8100")).await;
    let asked = validate(&work, &copy).await;
    assert_eq!(
        asked["data"]["validateModelCopy"]["state"], "VALIDATING",
        "{asked}"
    );
    let item = measure(&work, &token, &copy).await;
    refused_on_id(&validate(&work, &copy).await, "this one is validating");
    let listed = combinations(&work).await;
    assert_eq!(
        listed,
        json!([{ "copyId": copy, "variant": "qwen3:8b", "deviceName": "pve-01", "runtime": "llama_server",
            "version": "b8100", "backend": "cuda", "state": "VALIDATING", "validatedAt": null }])
    );

    let correct = json!({ "outcome": "succeeded", "cause": null, "seconds": 3, "cleanup": cleanup(),
        "model": { "copy": copy, "copyState": "validated", "bytes": 100, "files": 1 } });
    end(&work, &token, (&item, "done", correct)).await;
    assert_eq!(copies(&work).await[0]["state"], "VALIDATED");
    let listed = combinations(&work).await;
    assert_eq!(listed[0]["state"], "VALIDATED", "{listed}");
    let previous_pass = &listed[0]["validatedAt"];
    assert!(previous_pass.is_string(), "{listed}");

    // A different version of the runtime on the same server: the copy is downloaded again (K11 Section 11).
    model_report(&work, &token, &loaded(&copy, "ready", "b8200")).await;
    let listed = copies(&work).await;
    assert_eq!(listed[0]["state"], "DOWNLOADED", "{listed:?}");
    assert_eq!(listed[0]["reason"], "runtime_changed");
    let stale = combinations(&work).await;
    assert_eq!(stale[0]["state"], "DOWNLOADED");
    assert_eq!(&stale[0]["validatedAt"], previous_pass);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn rtr_030_the_listener_routes_only_a_fresh_validated_copy_on_its_own_device(
    pool: sqlx::PgPool,
) {
    use crate::daemon::harness::{DOCKER_HOST, Daemons};
    use crate::hub::start;
    use chrono::TimeDelta;

    let copy = validated_loaded_copy(&pool).await;
    let hub = Daemons::served(&pool, start()).await;
    let issued = hub
        .operate(
            "mutation($device: ID!) { issueModelAddressCredential(device: $device) { value } }",
            json!({"device": PVE_01}),
        )
        .await;
    let credential = issued["data"]["issueModelAddressCredential"]["value"]
        .as_str()
        .expect("model address credential");
    let catalog = hub.graphql(Some(credential), "{ modelAddressModels { id anima { variants { tag sizeBytes copies { node { id } runtime copyState load } } } } }", json!({})).await;
    assert_eq!(catalog["data"]["modelAddressModels"][0]["id"], "qwen3");
    let variant = &catalog["data"]["modelAddressModels"][0]["anima"]["variants"][0];
    assert_eq!(variant["sizeBytes"], 100);
    assert_eq!(
        variant["copies"][0],
        json!({"node":{"id":PVE_01},"runtime":"llama_server",
        "copyState":"validated","load":"ready"})
    );

    let request = "mutation($node: String) { routeModelRequest(model: \"qwen3:8b-q4_k_m\", node: $node, wait: 120) {
        copy node { id } server load choice code retryAfter resolved { model tag copy }
    } }";
    let route = hub.graphql(Some(credential), request, json!({})).await;
    assert_eq!(
        route["data"]["routeModelRequest"],
        json!({"copy":copy,"node":{"id":PVE_01},
        "server":SERVER,"load":"ready","choice":"loaded","code":null,"retryAfter":null,
            "resolved":{"model":"qwen3","tag":"8b-q4_k_m","copy":copy}})
    );
    let foreign = hub
        .graphql(Some(credential), request, json!({"node":DOCKER_HOST}))
        .await;
    assert_eq!(foreign["data"]["routeModelRequest"]["code"], "node_remote");
    hub.clock.advance(TimeDelta::seconds(61));
    let stale = hub.graphql(Some(credential), request, json!({})).await;
    assert_eq!(
        stale["data"]["routeModelRequest"]["load"], "loading",
        "{stale}"
    );
}

async fn validated_loaded_copy(pool: &sqlx::PgPool) -> Value {
    super::copies::seed_library(pool).await;
    let work = Work::new(pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    work.claim(&token, &model_claim(&json!([]))).await;
    super::model::hardware(&work).await;
    let pulled = super::copies::pull(&work, "qwen3:8b-q4_k_m").await;
    let copy = pulled["data"]["pullModel"]["id"].clone();
    finish(
        &work,
        &token,
        "model_pull",
        &super::copies::done(&copy, "downloaded"),
    )
    .await;
    model_report(&work, &token, &loaded(&copy, "ready", "b8100")).await;
    validate(&work, &copy).await;
    let item = measure(&work, &token, &copy).await;
    let correct = json!({ "outcome": "succeeded", "cause": null, "seconds": 3, "cleanup": cleanup(),
        "model": { "copy": copy, "copyState": "validated", "bytes": 100, "files": 1 } });
    end(&work, &token, (&item, "done", correct)).await;

    copy
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn pull_011_a_wrong_answer_leaves_the_copy_downloaded(pool: sqlx::PgPool) {
    let work = Work::new(&pool).await;
    let token = work.daemons.token_for(PVE_01).await;
    let copy = downloaded(&work, &token).await;
    model_report(&work, &token, &loaded(&copy, "active", "b8100")).await;
    validate(&work, &copy).await;
    let item = measure(&work, &token, &copy).await;

    let wrong =
        json!({ "outcome": "failed", "cause": "probe_failed", "seconds": 3, "cleanup": cleanup() });
    end(&work, &token, (&item, "failed", wrong)).await;
    let listed = work.daemons.operate(OUTCOMES, json!({})).await;
    let model = &listed["data"]["modelCopies"][0];
    let combination = &listed["data"]["modelCombinations"][0];
    assert_eq!(model["id"], copy);
    assert_eq!(model["place"]["id"], PVE_01);
    assert_eq!(model["state"], "DOWNLOADED", "{listed}");
    assert_eq!(model["reason"], "probe_failed");
    assert_eq!(combination["copyId"], model["id"]);
    assert_eq!(combination["deviceId"], model["place"]["id"]);
    assert_eq!(combination["state"], model["state"]);
    assert_eq!(combination["validatedAt"], Value::Null);

    let again = validate(&work, &copy).await;
    assert_eq!(
        again["data"]["validateModelCopy"]["state"], "VALIDATING",
        "a downloaded copy can be validated again: {again}"
    );
}
