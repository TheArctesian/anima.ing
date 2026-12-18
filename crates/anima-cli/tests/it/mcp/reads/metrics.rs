use serde_json::{Value, json};

use super::super::session::{Desk, LOGIN_TOKEN, hub};
use super::DEVICE;
use crate::kit::{Anima, fake_hub::data};

#[tokio::test]
async fn h67_metrics_share_week_units_timestamps_and_gaps_with_bounded_detail() {
    let hub = hub().await;
    let points: Vec<Value> = (0_i32..168)
        .filter(|index| !(42..47).contains(index))
        .map(|index| {
            let at = chrono::DateTime::UNIX_EPOCH + chrono::TimeDelta::hours(i64::from(index));
            json!({ "at": at, "value": f64::from(index), "min": null, "max": null })
        })
        .collect();
    hub.answer(
        "DeviceMetrics",
        data(json!({ "device": {
            "id": DEVICE, "name": "atlas", "storage":{"report":{"sampledAt":"2026-12-16T00:00:00Z","dockerMount":"/","folders":[{"id":"cache","mount":"/","path":"/cache","bytes":4096}]}},
            "metrics": [{ "kind": "NETWORK_OUT_BPS", "label": "eth0", "gpuIndex": null, "points": points }],
        }})),
    );
    let run = Anima::new()
        .with("ANIMA_TOKEN", LOGIN_TOKEN)
        .run(&[
            "device",
            "metrics",
            DEVICE,
            "--range",
            "week",
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    let cli = run.json();
    let (mut session, _) = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await;
    let result = session
        .call(
            "anima_device_metrics",
            json!({ "device": DEVICE, "range": "WEEK", "detail": true }),
        )
        .await;
    let mcp = &result["structuredContent"];
    assert_eq!(mcp["device"]["id"], DEVICE);
    assert_eq!(mcp["range"], cli["range"]);
    assert_eq!(mcp["resolutionSeconds"], 3600);
    assert_eq!(mcp["resolutionSeconds"], cli["resolutionSeconds"]);
    assert_eq!(cli["storage"]["report"]["folders"][0]["path"], "/cache");
    assert_eq!(mcp["storage"], cli["storage"]);
    let cli_series = &cli["metrics"][0];
    let mcp_series = &mcp["series"][0];
    assert_eq!(mcp_series["unit"], "B/s");
    assert_eq!(mcp_series["unit"], cli_series["unit"]);
    assert_eq!(mcp_series["gapCount"], 1);
    assert_eq!(mcp_series["gapCount"], cli_series["gapCount"]);
    assert_eq!(cli_series["truncated"], false);
    assert_eq!(mcp_series["truncated"], true);
    let shown = mcp_series["points"].as_array().expect("bounded detail");
    assert_eq!(shown.len(), 60);
    assert_eq!(shown.first(), points.first());
    assert_eq!(shown.last(), points.last());
    assert_eq!(mcp_series["lastAt"], points.last().unwrap()["at"]);
    session.finish().await;
}
