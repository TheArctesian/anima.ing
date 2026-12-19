//! The CLI and MCP address the same model copy, with a separate confirmation for removal (H97).

mod memory_policy;
mod removal_choice;

use serde_json::{Value, json};

use crate::kit::{
    Anima, Outcome,
    fake_hub::{FakeHub, data, refusal},
};
use crate::mcp::session::{Desk, LOGIN_TOKEN, assert_protocol_only, hub};

const MACHINE: &str = "0190a000-0000-7000-8002-000000000002";
const OTHER_MACHINE: &str = "0190a000-0000-7000-8002-000000000003";
const ADDRESS: &str = "qwen3:8b-q4_k_m";
const COPY: &str = "0190a000-0000-7000-8003-000000000004";
const OTHER_COPY: &str = "0190a000-0000-7000-8003-000000000005";
const BYTES: f64 = 4_700_000_000.0;

async fn anima(hub: &FakeHub, command: &[&str]) -> Outcome {
    let mut words = command.to_vec();
    words.extend(["--hub", hub.origin.as_str(), "--json"]);
    Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&words)
        .await
}

fn row(copy: &str, machine: &str, name: &str, state: &str) -> Value {
    json!({
        "id": copy, "address": ADDRESS, "state": state, "sizeBytes": BYTES,
        "place": { "kind": "MACHINE", "id": machine, "name": name }
    })
}

fn listed() -> Value {
    let mut first = row(COPY, MACHINE, "pop-os", "DOWNLOADING");
    let mut other = row(OTHER_COPY, OTHER_MACHINE, "nas", "DOWNLOADED");
    for copy in [&mut first, &mut other] {
        copy["origin"] = json!("PULLED");
        copy["format"] = json!("GGUF");
        copy["quantisation"] = json!("Q4_K_M");
        copy["repository"] = json!("unsloth/Qwen3-8B-GGUF");
        copy["fileCount"] = json!(1);
        copy["createdAt"] = json!("2026-12-11T10:00:00Z");
        copy["progress"] = Value::Null;
        copy["reason"] = Value::Null;
        copy["load"] = Value::Null;
    }
    first["progress"] = json!({
        "bytes": 32.0, "totalBytes": BYTES, "bytesPerSecond": 10.0, "secondsLeft": null
    });
    json!([first, other])
}

fn removes(hub: &FakeHub) -> Vec<Value> {
    hub.seen()
        .into_iter()
        .filter(|request| request.operation == "ModelCopyRemove")
        .map(|request| request.variables)
        .collect()
}

#[tokio::test]
async fn h97_cli_confirms_removal_and_targets_only_the_chosen_copy() {
    let hub = hub().await;
    hub.answer("ModelCopies", data(json!({ "modelCopies": listed() })));
    hub.answer("ModelCopyRemove", data(json!({ "removeModelCopy": null })));
    let refused = anima(&hub, &["model", "remove", MACHINE, ADDRESS, "--no-input"]).await;
    assert_eq!(refused.code, 2, "{refused:?}");
    assert!(refused.stderr.contains("--yes"), "{refused:?}");
    assert_eq!(removes(&hub), Vec::<Value>::new());

    let accepted = anima(&hub, &["model", "remove", MACHINE, ADDRESS, "--yes"]).await;
    assert_eq!(accepted.code, 0, "{accepted:?}");
    assert_eq!(accepted.json(), Value::Null);
    assert_eq!(removes(&hub), [json!({ "id": COPY })]);
}

#[tokio::test]
async fn h97_mcp_requires_the_exact_machine_copy_id_and_lists_observed_progress() {
    let hub = hub().await;
    let copies = listed();
    hub.answer("ModelCopies", data(json!({ "modelCopies": copies })));
    hub.answer("ModelCopyRemove", data(json!({ "removeModelCopy": null })));
    let cli = anima(&hub, &["model", "copies"]).await;
    assert_eq!(cli.code, 0, "{cli:?}");

    let (mut session, _) = Desk::new()
        .start(&hub, LOGIN_TOKEN, &["--allow-write"])
        .await;
    let list = session.call("anima_model_copies", json!({})).await;
    assert_eq!(list["isError"], false, "{list}");
    assert_eq!(list["structuredContent"]["copies"], cli.json());
    assert_eq!(
        list["structuredContent"]["copies"][0]["progress"]["bytes"],
        32.0
    );
    assert_eq!(list["structuredContent"]["copies"][1]["id"], OTHER_COPY);

    let wrong = session
        .call(
            "anima_model_remove",
            json!({
                "device": MACHINE, "model": ADDRESS, "confirm": OTHER_COPY
            }),
        )
        .await;
    assert_eq!(wrong["isError"], true, "{wrong}");
    assert_eq!(removes(&hub), Vec::<Value>::new());

    let result = session
        .call(
            "anima_model_remove",
            json!({
                "device": MACHINE, "model": ADDRESS, "confirm": COPY
            }),
        )
        .await;
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"]["copy"], Value::Null);
    assert_eq!(removes(&hub), [json!({ "id": COPY })]);
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, LOGIN_TOKEN);
}

#[tokio::test]
async fn h97_pull_matches_the_machine_variant_and_preserves_the_duplicate_refusal() {
    let hub = hub().await;
    let queued = data(json!({ "pullModel": row(COPY, MACHINE, "pop-os", "QUEUED") }));
    hub.answer("ModelPull", queued.clone())
        .answer("ModelPull", queued);
    hub.answer(
        "ModelPull",
        refusal("VALIDATION", "This machine already has this variant."),
    );
    let cli = anima(&hub, &["model", "pull", MACHINE, ADDRESS]).await;
    assert_eq!(cli.code, 0, "{cli:?}");
    let (mut session, _) = Desk::new()
        .start(&hub, LOGIN_TOKEN, &["--allow-write"])
        .await;
    let arguments = json!({ "device": MACHINE, "model": ADDRESS });
    let result = session.call("anima_model_pull", arguments.clone()).await;
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"]["copy"], cli.json());
    let duplicate = session.call("anima_model_pull", arguments).await;
    assert_eq!(duplicate["isError"], true, "{duplicate}");
    assert!(
        duplicate
            .to_string()
            .contains("This machine already has this variant.")
    );

    let sent = hub.seen();
    let variables: Vec<_> = sent
        .iter()
        .filter(|request| request.operation == "ModelPull")
        .map(|request| &request.variables)
        .collect();
    assert_eq!(
        variables,
        vec![&json!({ "deviceId": MACHINE, "model": ADDRESS }); 3]
    );
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, LOGIN_TOKEN);
}
