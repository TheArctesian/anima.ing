//! A model scan and its discovered files through the CLI and MCP (H98).

use serde_json::{Value, json};

use crate::kit::fake_hub::{data, refusal};
use crate::mcp::session::{Desk, LOGIN_TOKEN, assert_protocol_only, hub};

use super::anima;

const MACHINE: &str = "0190a000-0000-7000-8002-000000000002";
const JOB: &str = "0190a000-0000-7000-8003-000000000003";
const OTHER_JOB: &str = "0190a000-0000-7000-8003-000000000004";
const COPY: &str = "0190a000-0000-7000-8004-000000000004";
const AT: &str = "2026-12-11T10:00:00Z";

fn scan(id: &str, kind: &str, state: &str) -> Value {
    let ended = (state == "DONE").then_some(AT);
    data(
        json!({ "job": { "job": { "id": id, "type": kind, "state": state, "endedAt": ended },
        "log": "This job log must not be selected." } }),
    )
}

fn discovery(key: char, name: &str, format: &str, usable: bool) -> Value {
    json!({ "found": key.to_string().repeat(64), "name": name, "format": format, "usable": usable,
        "tool": "OLLAMA", "place": place(), "fileCount": 1, "sizeBytes": 100.0, "readAt": AT })
}

fn place() -> Value {
    json!({ "id": MACHINE, "kind": "MACHINE", "name": "pop-os" })
}

#[tokio::test]
async fn h98_scan_state_and_use_in_place_agree_across_transports() {
    let hub = hub().await;
    let models = [
        discovery('a', "qwen3:8b", "GGUF", true),
        discovery('b', "source.safetensors", "SAFETENSORS", false),
    ];
    let copy = json!({ "id": COPY, "address": "qwen3:8b", "origin": "FOUND", "state": "QUEUED",
        "sizeBytes": 100.0, "place": place() });
    hub.answer("FindModels", data(json!({ "findModels": JOB })))
        .answer("ModelScan", scan(JOB, "model_report", "QUEUED"))
        .answer("ModelScan", scan(JOB, "model_report", "DONE"))
        .answer("FoundModels", data(json!({ "foundModels": models })))
        .answer("UseFoundModel", data(json!({ "useFoundModel": copy })));

    let cli_find = anima(&hub, &["model", "find", MACHINE, "--json"]).await;
    assert_eq!(cli_find.code, 0, "{cli_find:?}");
    assert_eq!(cli_find.json(), JOB);
    let queued = anima(&hub, &["model", "found", "--scan", JOB, "--json"]).await;
    assert_eq!(queued.code, 0, "{queued:?}");
    assert_eq!(queued.json()["scan"]["state"], "QUEUED");
    let complete = anima(&hub, &["model", "found", "--scan", JOB, "--json"]).await;
    assert_eq!(complete.code, 0, "{complete:?}");
    assert_eq!(complete.json()["scan"]["state"], "DONE");
    let legacy = anima(&hub, &["model", "found", "--json"]).await;
    assert_eq!(complete.json()["found"], legacy.json());
    assert_eq!(legacy.json()[1]["usable"], false);

    let (mut session, _) = Desk::new()
        .start(&hub, LOGIN_TOKEN, &["--allow-write"])
        .await;
    let found = session
        .call("anima_model_find", json!({ "device": MACHINE }))
        .await;
    assert_eq!(found["structuredContent"]["job"], JOB, "{found}");
    let inspected = session
        .call("anima_model_found", json!({ "scan": JOB }))
        .await;
    assert_eq!(inspected["structuredContent"], complete.json());
    let use_args = json!({ "device": MACHINE, "model": "qwen3:8b" });
    let used = session.call("anima_model_use", use_args).await;
    assert_eq!(used["structuredContent"]["copy"], copy, "{used}");
    let request = hub.seen();
    for scan in request.iter().filter(|req| req.operation == "ModelScan") {
        assert_eq!(scan.variables["id"], JOB);
        assert!(
            !scan
                .query
                .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
                .any(|word| word == "log")
        );
    }
    let adoption = request
        .iter()
        .find(|req| req.operation == "UseFoundModel")
        .expect("adoption");
    assert_eq!(
        adoption.variables,
        json!({ "deviceId": MACHINE, "found": "a".repeat(64) })
    );
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, LOGIN_TOKEN);
}

#[tokio::test]
async fn h98_scan_review_refuses_other_work_and_use_keeps_the_hub_refusal() {
    let hub = hub().await;
    hub.answer("ModelScan", scan(JOB, "model_pull", "DONE"))
        .answer("ModelScan", scan(OTHER_JOB, "model_report", "DONE"))
        .answer("FoundModels", data(json!({ "foundModels": [discovery('b', "source.safetensors", "SAFETENSORS", false)] })))
        .answer("UseFoundModel", refusal("VALIDATION", "Only a GGUF model can be used where it is."));
    let unrelated = anima(&hub, &["model", "found", "--scan", JOB, "--json"]).await;
    assert_ne!(unrelated.code, 0, "{unrelated:?}");
    assert!(
        unrelated.stderr.contains("No such model scan."),
        "{unrelated:?}"
    );
    let (mut session, _) = Desk::new()
        .start(&hub, LOGIN_TOKEN, &["--allow-write"])
        .await;
    let missing = session
        .call("anima_model_found", json!({ "scan": JOB }))
        .await;
    assert_eq!(missing["isError"], true, "{missing}");
    assert!(
        missing.to_string().contains("No such model scan."),
        "{missing}"
    );
    assert!(
        hub.seen()
            .iter()
            .all(|request| request.operation != "FoundModels")
    );
    let refused = session
        .call(
            "anima_model_use",
            json!({ "device": MACHINE, "model": "source.safetensors" }),
        )
        .await;
    assert_eq!(refused["isError"], true, "{refused}");
    assert!(
        refused.to_string().contains("Only a GGUF model"),
        "{refused}"
    );
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, LOGIN_TOKEN);
}
