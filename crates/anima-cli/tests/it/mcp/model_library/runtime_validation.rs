//! H99 runtime validation and the same optional outcome reason through the CLI and MCP (PULL-011, RTC-007).

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, assert_protocol_only, hub};

use super::anima;

const COPY: &str = "0190a000-0000-7000-8004-000000000004";
const OTHER: &str = "0190a000-0000-7000-8004-000000000005";
const MACHINE: &str = "0190a000-0000-7000-8002-000000000002";
const OTHER_MACHINE: &str = "0190a000-0000-7000-8002-000000000003";
const AT: &str = "2026-12-11T10:00:00Z";

fn combination(copy: &str, machine: &str, state: &str, passed: Option<&str>) -> Value {
    json!({ "copyId": copy, "variant": "qwen3:8b", "model": "qwen3", "deviceId": machine,
        "deviceName": "pve-01", "runtime": "llama_server", "version": "b8100", "backend": "cuda",
        "state": state, "validatedAt": passed })
}

fn reason(id: &str, machine: &str, state: &str, cause: &str) -> Value {
    json!({ "id": id, "place": { "id": machine }, "state": state, "reason": cause })
}

async fn validation_fixture() -> (FakeHub, Value) {
    let hub = hub().await;
    let copy = json!({ "id": COPY, "address": "qwen3:8b", "state": "VALIDATING",
        "place": { "id": MACHINE, "kind": "MACHINE", "name": "pve-01" } });
    hub.answer(
        "ModelCopyValidate",
        data(json!({ "validateModelCopy": copy })),
    )
    .answer(
        "ModelCombinations",
        data(json!({ "modelCombinations": [
            combination(COPY, MACHINE, "DOWNLOADED", None),
            combination(OTHER, OTHER_MACHINE, "VALIDATED", Some(AT)),
        ] })),
    )
    .answer(
        "ModelCombinationReasons",
        data(json!({ "modelCopies": [
            reason(COPY, OTHER_MACHINE, "DOWNLOADED", "wrong_machine"),
            reason(OTHER, OTHER_MACHINE, "DOWNLOADED", "old_reason"),
            reason(COPY, MACHINE, "DOWNLOADED", "probe_failed"),
        ] })),
    );

    (hub, copy)
}

#[tokio::test]
async fn h99_validation_and_detailed_combinations_follow_the_exact_copy() {
    let (hub, copy) = validation_fixture().await;
    let asked = anima(&hub, &["model", "validate", COPY, "--json"]).await;
    assert_eq!(asked.code, 0, "{asked:?}");
    assert_eq!(asked.json(), copy);
    let legacy = anima(&hub, &["model", "combinations", "--json"]).await;
    assert_eq!(legacy.code, 0, "{legacy:?}");
    assert!(legacy.json()[0].get("reason").is_none());
    assert!(
        hub.seen()
            .iter()
            .all(|request| request.operation != "ModelCombinationReasons")
    );

    let detailed = anima(&hub, &["model", "combinations", "--detail", "--json"]).await;
    assert_eq!(detailed.code, 0, "{detailed:?}");
    let rows = detailed.json();
    assert_eq!(rows[0]["copyId"], COPY);
    assert_eq!(rows[0]["reason"], "probe_failed");
    assert_eq!(rows[0]["state"], "DOWNLOADED");
    assert_eq!(rows[1]["validatedAt"], AT);
    assert_eq!(rows[1]["reason"], Value::Null);

    let (mut session, _) = Desk::new().start(&hub, API_KEY, &["--allow-write"]).await;
    let requested = session
        .call("anima_model_validate", json!({ "copy": COPY }))
        .await;
    assert_eq!(requested["structuredContent"]["copy"], copy);
    let plain = session.call("anima_model_combinations", json!({})).await;
    assert_eq!(plain["structuredContent"]["combinations"], legacy.json());
    let result = session
        .call("anima_model_combinations", json!({ "detail": true }))
        .await;
    assert_eq!(result["structuredContent"]["combinations"], rows);
    let calls = hub.seen();
    assert_eq!(
        calls
            .iter()
            .filter(|call| call.operation == "ModelCopyValidate")
            .count(),
        2
    );
    assert!(
        calls
            .iter()
            .filter(|call| call.operation == "ModelCopyValidate")
            .all(|call| call.variables == json!({ "id": COPY }))
    );
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}
