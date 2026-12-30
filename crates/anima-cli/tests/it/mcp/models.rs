//! PULL-011, RTC-007: the validation of a copy and its combinations, with the runtime of each, through
//! `anima_model_validate` and `anima_model_combinations`.

use serde_json::json;

use super::reads::DEVICE;
use super::session::{API_KEY, Desk, assert_protocol_only, hub};
use crate::kit::fake_hub::data;

#[tokio::test]
async fn pull_011_model_validate_sends_the_copy_and_combinations_lists_each_runtime() {
    let hub = hub().await;
    let copy = "0192f6aa-0000-7000-8000-0000000000c1";
    let validating = json!({ "id": copy, "address": "qwen3:8b-q4_k_m", "state": "VALIDATING",
        "place": { "kind": "MACHINE", "id": DEVICE, "name": "pop-os" } });
    hub.answer(
        "ModelCopyValidate",
        data(json!({ "validateModelCopy": validating })),
    );
    let combination = json!({ "copyId": copy, "variant": "qwen3:8b-q4_k_m", "model": "qwen3",
        "deviceId": DEVICE, "deviceName": "pop-os", "runtime": "llama_server", "version": "b8100",
        "backend": "cuda", "state": "VALIDATED", "validatedAt": "2026-11-28T10:00:00Z" });
    hub.answer(
        "ModelCombinations",
        data(json!({ "modelCombinations": [combination] })),
    );
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;

    let answer = session
        .call("anima_model_validate", json!({ "copy": copy }))
        .await;
    assert_eq!(answer["isError"], false, "{answer}");
    assert_eq!(
        answer["structuredContent"]["copy"]["state"], "VALIDATING",
        "{answer}"
    );
    let sent = hub.seen().pop().expect("a validation");
    assert_eq!(sent.variables["id"], copy);

    let answer = session.call("anima_model_combinations", json!({})).await;
    assert_eq!(answer["isError"], false, "{answer}");
    let listed = &answer["structuredContent"]["combinations"];
    assert_eq!(listed[0]["runtime"], "llama_server", "{answer}");
    assert_eq!(listed[0]["state"], "VALIDATED");
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}
