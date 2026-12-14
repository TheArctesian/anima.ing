//! Exact disposable threshold transport and projection.

#[path = "threshold/mcp.rs"]
mod mcp;

use serde_json::{Value, json};

use crate::{
    kit::{
        Anima, Outcome,
        fake_hub::{FakeHub, data},
    },
    mcp::session::{API_KEY, hub},
};

const DEVICE: &str = "0190a000-0000-7000-8002-000000000001";
const CALLER: &str = "0190a000-0000-7000-8002-000000000002";
const REQUEST: &str = "0190a000-0000-7000-8002-000000000003";
const RULE: &str = "0190a000-0000-7000-8002-000000000004";
const REVISION: &str = "0190a000-0000-7000-8002-000000000005";

async fn run(hub: &FakeHub, words: &[&str]) -> Outcome {
    let args: Vec<_> = ["device", "threshold"]
        .into_iter()
        .chain(words.iter().copied())
        .chain(["--hub", &hub.origin, "--json"])
        .collect();
    Anima::new().with("ANIMA_TOKEN", API_KEY).run(&args).await
}

fn observation() -> Value {
    json!({
        "id": RULE, "revision": REVISION, "metric": "CPU", "thresholdBasisPoints": 7500,
        "muteUntil": null, "deliveryMuted": false, "incident": null,
        "evidence": {"state": "UNKNOWN", "windowEnd": "2026-12-11T18:00:00Z",
                     "observedAt": "2026-12-11T18:00:21Z", "expectedSlots": 18,
                     "observedSlots": 6, "minuteMeansPercent": [0.0, null, null]},
    })
}

fn request() -> Value {
    json!({
        "id": REQUEST, "deviceId": DEVICE, "ruleId": null, "ruleRevision": null,
        "revision": REVISION, "operation": "CREATE", "state": "PENDING",
        "expiresAt": "2026-12-11T18:15:00Z",
    })
}

#[tokio::test]
async fn h125_threshold_list_keeps_missing_and_zero_observations() {
    let hub = hub().await;
    hub.answer(
        "DeviceThresholdList",
        data(json!({ "deviceThresholdAlerts": [observation()] })),
    );
    let output = run(&hub, &["list", DEVICE]).await;
    assert_eq!(output.code, 0, "{output:?}");
    assert_eq!(
        output.json(),
        json!({ "deviceId": DEVICE, "alerts": [observation()] })
    );
    let reads = hub.seen();
    assert_eq!(reads.len(), 1);
    assert_eq!(reads[0].operation, "DeviceThresholdList");
    assert_eq!(reads[0].variables, json!({"deviceId":DEVICE}));
}

#[tokio::test]
async fn h125_threshold_prepare_sends_one_exact_inert_proposal_and_checks_receipt_id() {
    let hub = hub().await;
    hub.answer(
        "DeviceThresholdPrepare",
        data(json!({ "prepareDeviceThresholdChange": request() })),
    );
    hub.answer(
        "DeviceThresholdStatus",
        data(json!({ "deviceThresholdChange": request() })),
    );
    let prepared = prepare(&hub).await;
    assert_eq!(prepared.code, 0, "{prepared:?}");
    let mut expected = request();
    expected["reviewPath"] = json!(format!(
        "/hosting/machines/{DEVICE}/thresholds/review/{REQUEST}"
    ));
    assert_eq!(prepared.json(), expected);
    let saved = run(&hub, &["status", REQUEST]).await;
    assert_eq!(saved.code, 0, "{saved:?}");
    assert_eq!(saved.json(), expected);
    let mismatch = run(&hub, &["status", CALLER]).await;
    assert_ne!(mismatch.code, 0, "{mismatch:?}");

    let calls = hub.seen();
    assert_eq!(calls.len(), 3);
    assert_eq!(calls[0].operation, "DeviceThresholdPrepare");
    assert_eq!(
        calls[0].variables,
        json!({
            "input": { "deviceId": DEVICE, "requestId": CALLER,
                       "change": { "create": {"metric": "CPU", "thresholdBasisPoints": 7500,
                                              "destinationIds": []} } }
        })
    );
    assert_eq!(calls[1].operation, "DeviceThresholdStatus");
    assert_eq!(calls[1].variables, json!({"id":REQUEST}));
    assert_eq!(calls[2].operation, "DeviceThresholdStatus");
    assert_eq!(calls[2].variables, json!({"id":CALLER}));
}

#[tokio::test]
async fn h125_threshold_prepare_refuses_a_reply_for_a_different_operation() {
    let hub = hub().await;
    let mut wrong = request();
    wrong["operation"] = json!("MUTE");
    hub.answer(
        "DeviceThresholdPrepare",
        data(json!({ "prepareDeviceThresholdChange": wrong })),
    );
    let result = prepare(&hub).await;
    assert_ne!(result.code, 0, "{result:?}");
    assert!(!result.stdout.contains("/thresholds/review/"));
    assert_eq!(hub.seen().len(), 1);
}

async fn prepare(hub: &FakeHub) -> Outcome {
    run(
        hub,
        &[
            "prepare",
            DEVICE,
            "--request-id",
            CALLER,
            "create",
            "--metric",
            "cpu",
            "--threshold-basis-points",
            "7500",
        ],
    )
    .await
}
