//! Model library selection from the real CLI and MCP entry points (H93), and the fit of a model (H96, FIT-005).
mod discovered;
mod discovery;
mod endpoint;
mod sources;

use serde_json::{Value, json};

use crate::kit::{
    Anima, Outcome,
    fake_hub::{FakeHub, data},
};
use crate::mcp::session::{API_KEY, Desk, LOGIN_TOKEN, assert_protocol_only, hub};

const ADDRESS: &str = "qwen3:8b-q4_k_m";
const REPOSITORY: &str = "unsloth/Qwen3-8B-GGUF";
const BYTES: f64 = 4_700_000_000.0;
const HASH: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

mod runtime_validation;

fn listed() -> Value {
    json!({
        "name": "qwen3", "family": "qwen3", "parameterCount": 8_200_000_000.0,
        "contextLength": 32768, "capabilities": ["CHAT", "TOOLS"], "licence": "Apache-2.0",
        "publisher": "Qwen", "sourceRepositories": [REPOSITORY], "aliases": ["coder"],
        "variants": [{ "address": ADDRESS, "tag": "8b-q4_k_m", "format": "GGUF",
            "quantisation": "Q4_K_M", "sourceRepository": REPOSITORY, "sizeBytes": BYTES }]
    })
}

fn described() -> Value {
    let mut model = listed();
    model["layerCount"] = json!(36);
    model["hiddenSize"] = json!(4096);
    model["attentionHeads"] = json!(32);
    model["keyValueHeads"] = json!(8);
    model["addedAt"] = json!("2026-12-11T10:00:00Z");
    model["variants"][0]["revision"] = json!("a".repeat(40));
    model["variants"][0]["files"] =
        json!([{ "path": "qwen.gguf", "sizeBytes": BYTES, "sha256": HASH }]);
    model
}

async fn anima(hub: &FakeHub, command: &[&str]) -> Outcome {
    let mut words = command.to_vec();
    words.extend(["--hub", hub.origin.as_str()]);
    Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&words)
        .await
}

#[tokio::test]
async fn h93_library_list_preserves_model_and_variant_metadata_across_cli_and_mcp() {
    let hub = hub().await;
    hub.answer("ModelList", data(json!({ "libraryModels": [listed()] })));
    let command = anima(&hub, &["model", "list", "--json"]).await;
    assert_eq!(command.code, 0, "{command:?}");
    let models = command.json();
    let (mut session, _) = Desk::new().start(&hub, API_KEY, &[]).await;
    let result = session.call("anima_model_list", json!({})).await;
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"]["models"], models);
    let model = &models[0];
    assert_eq!(model["publisher"], "Qwen");
    assert_eq!(model["licence"], "Apache-2.0");
    assert_eq!(model["capabilities"], json!(["CHAT", "TOOLS"]));
    assert_eq!(model["sourceRepositories"], json!([REPOSITORY]));
    assert_eq!(model["variants"][0]["address"], ADDRESS);
    assert_eq!(model["variants"][0]["tag"], "8b-q4_k_m");
    assert_eq!(model["variants"][0]["sourceRepository"], REPOSITORY);
    assert_eq!(model["variants"][0]["sizeBytes"], BYTES);
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}

#[tokio::test]
async fn h93_library_detail_agrees_on_the_pinned_variant_files() {
    let hub = hub().await;
    hub.answer("ModelShow", data(json!({ "libraryModel": described() })));
    let command = anima(&hub, &["model", "show", ADDRESS, "--json"]).await;
    assert_eq!(command.code, 0, "{command:?}");
    let model = command.json();
    let (mut session, _) = Desk::new().start(&hub, API_KEY, &[]).await;
    let result = session
        .call(
            "anima_model_show",
            json!({ "name": ADDRESS, "detail": true }),
        )
        .await;
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(result["structuredContent"]["model"], model);
    let variant = &model["variants"][0];
    assert_eq!(variant["address"], ADDRESS);
    assert_eq!(variant["revision"], "a".repeat(40));
    assert_eq!(variant["files"][0]["sha256"], HASH);
    assert_eq!(variant["files"][0]["sizeBytes"], BYTES);
    let summary = session
        .call("anima_model_show", json!({ "name": ADDRESS }))
        .await;
    assert_eq!(summary["isError"], false, "{summary}");
    let short = &summary["structuredContent"]["model"]["variants"][0];
    assert_eq!(short["address"], ADDRESS);
    assert!(short.get("files").is_none());
    let seen = hub.seen();
    let requests: Vec<_> = seen
        .iter()
        .filter(|read| read.operation == "ModelShow")
        .collect();
    assert_eq!(requests.len(), 3);
    assert!(
        requests
            .iter()
            .all(|read| read.variables["name"] == ADDRESS)
    );
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}

const TARGET: &str = "0190a000-0000-7000-8002-000000000002";
const FIT_CONTEXT: &str = "40960";

fn estimate(state: &str, placement: Option<&str>, reason: &str) -> Value {
    let measured = placement.is_some();
    json!({
        "variant": "8b-q4_k_m", "address": ADDRESS,
        "place": { "kind": "MACHINE", "id": TARGET, "name": "pop-os" },
        "state": state, "placement": placement, "backend": placement.map(|kind| {
            if kind == "CPU" { "cpu" } else { "cuda" }
        }),
        "contextTokens": measured.then_some(32768),
        "largestContext": (state == "REDUCED_CONTEXT").then_some(12288), "sizeBytes": BYTES,
        "neededBytes": measured.then_some(5_200_000_000.0),
        "speed": measured.then(|| json!({ "low": 8.5, "high": 21.5, "basis": "GPU + CPU" })),
        "usableBytes": measured.then_some(6_000_000_000.0),
        "reason": reason
    })
}

async fn compare_fit(expected: &Value) {
    let hub = hub().await;
    hub.answer("ModelFits", data(json!({ "modelFits": expected })));
    let command = anima(
        &hub,
        &[
            "model",
            "fit",
            ADDRESS,
            "--device",
            TARGET,
            "--context-tokens",
            FIT_CONTEXT,
            "--json",
        ],
    )
    .await;
    assert_eq!(command.code, 0, "{command:?}");
    assert_eq!(&command.json(), expected);
    let (mut session, _) = Desk::new().start(&hub, API_KEY, &[]).await;
    let result = session
        .call(
            "anima_model_fit",
            json!({ "model": ADDRESS, "device": TARGET, "context": 40960 }),
        )
        .await;
    assert_eq!(result["isError"], false, "{result}");
    assert_eq!(&result["structuredContent"]["fits"], expected);
    let sent = hub.seen();
    assert!(sent.iter().all(|entry| {
        matches!(
            entry.operation.as_str(),
            "Me" | "KeyPermissions" | "ModelFits"
        )
    }));
    let fits: Vec<_> = sent
        .iter()
        .filter(|entry| entry.operation == "ModelFits")
        .collect();
    assert_eq!(fits.len(), 2);
    for read in fits {
        assert_eq!(
            read.variables,
            json!({
                "model": ADDRESS, "filter": { "deviceId": TARGET, "contextTokens": 40960 }
            })
        );
    }
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}

#[tokio::test]
async fn h96_selected_model_fit_preserves_the_hub_evaluation_across_cli_and_mcp() {
    for (state, placement, reason) in [
        (
            "FITS",
            Some("PARTIAL"),
            "Fits with part of the model in the system memory.",
        ),
        (
            "REDUCED_CONTEXT",
            Some("GPU"),
            "Fits only at 12288 tokens of context or fewer, not at 32768.",
        ),
        (
            "TOO_LARGE",
            Some("CPU"),
            "Needs more memory than the policy allows.",
        ),
        (
            "UNKNOWN",
            None,
            "The model files do not give the layer shape.",
        ),
    ] {
        compare_fit(&json!([estimate(state, placement, reason)])).await;
    }
    compare_fit(&json!([])).await;
}

#[tokio::test]
async fn h96_model_fit_uses_the_named_hub_and_the_numeric_estimate_context() {
    let current = FakeHub::start().await;
    let named = FakeHub::start().await;
    named.answer("ModelFits", data(json!({ "modelFits": [] })));
    let anima = Anima::new().with("ANIMA_TOKEN", LOGIN_TOKEN);
    for (name, hub) in [("current", &current), ("named", &named)] {
        let result = anima.run(&["context", "add", name, &hub.origin]).await;
        assert_eq!(result.code, 0, "{result:?}");
    }
    let result = anima
        .run(&[
            "model",
            "fit",
            ADDRESS,
            "--device",
            TARGET,
            "--context",
            "named",
            "--context-tokens",
            FIT_CONTEXT,
            "--json",
        ])
        .await;
    assert_eq!(result.code, 0, "{result:?}");
    assert_eq!(result.json(), json!([]));
    assert!(current.seen().is_empty());
    let seen = named.seen();
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].operation, "ModelFits");
    assert_eq!(seen[0].variables["filter"]["contextTokens"], 40960);
}

mod copy_lifecycle;
