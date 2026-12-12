//! Read-only operator snapshot limits and local filtering.

use serde_json::{Value, json};

use super::super::containers;
use super::{APP, DEVICE, TOKEN};
use crate::kit::{
    Anima,
    fake_hub::{FakeHub, data},
};

fn log() -> Value {
    json!({ "containerLog": {
        "lines": [
            { "at": "2026-11-18T18:00:00+00:00", "text": "listening on :3000" },
            { "at": null, "text": "ready" }
        ],
        "cut": false
    } })
}

#[tokio::test]
async fn host_001_containers_logs_finds_the_container_by_name_and_prints_its_lines() {
    let hub = FakeHub::start().await;
    hub.answer("ContainerList", data(containers()));
    hub.answer("ContainerLogRead", data(log()));
    let run = Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .run(&[
            "containers",
            "logs",
            DEVICE,
            "dawarich_app",
            "--lines",
            "50",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.stdout, "listening on :3000\nready\n");
    let sent = hub.seen().pop().expect("a log read");
    assert_eq!(sent.variables["containerId"], APP);
    assert_eq!(sent.variables["lines"], 50);
    assert_eq!(sent.variables["deviceId"], DEVICE);
}

#[tokio::test]
async fn host_001_containers_logs_takes_an_identifier_and_shows_times_when_asked() {
    let hub = FakeHub::start().await;
    hub.answer("ContainerLogRead", data(log()));
    let run = Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .run(&[
            "containers",
            "logs",
            DEVICE,
            "4f5c1d2e3a4b",
            "--timestamps",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(
        run.stdout,
        "2026-11-18T18:00:00+00:00 listening on :3000\nready\n"
    );
    let seen = hub.seen();
    assert_eq!(seen.len(), 1, "no list is read for an identifier");
    assert_eq!(seen[0].variables["containerId"], "4f5c1d2e3a4b");
    assert_eq!(seen[0].variables["lines"], Value::Null);
}

#[tokio::test]
async fn h80_contains_filters_only_the_local_snapshot_and_keeps_truncation() {
    let hub = FakeHub::start().await;
    let mut snapshot = log();
    snapshot["containerLog"]["cut"] = json!(true);
    hub.answer("ContainerLogRead", data(snapshot));
    let run = Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .run(&[
            "containers",
            "logs",
            DEVICE,
            APP,
            "--contains",
            "  LISteNing ",
            "--lines",
            "100",
            "--json",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(
        serde_json::from_str::<Value>(&run.stdout).unwrap(),
        json!({ "lines": [{ "at": "2026-11-18T18:00:00+00:00", "text": "listening on :3000" }], "cut": true })
    );
    let seen = hub.seen();
    let [sent] = seen.as_slice() else {
        panic!("expected one snapshot read, got {}", seen.len());
    };
    assert_eq!(sent.operation, "ContainerLogRead");
    assert_eq!(
        sent.variables,
        json!({ "deviceId": DEVICE, "containerId": APP, "lines": 100 })
    );
}

#[tokio::test]
async fn host_001_containers_logs_of_an_unknown_name_reads_no_log() {
    let hub = FakeHub::start().await;
    hub.answer("ContainerList", data(containers()));
    let run = Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .run(&["containers", "logs", DEVICE, "nginx", "--hub", &hub.origin])
        .await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(
        run.stderr
            .contains("The device has no container named nginx."),
        "{}",
        run.stderr
    );
    assert_eq!(hub.seen().len(), 1);
}

#[tokio::test]
async fn cmd_021_containers_logs_refuses_a_number_of_lines_outside_1_to_1000() {
    let hub = FakeHub::start().await;
    let run = Anima::new()
        .with("ANIMA_TOKEN", TOKEN)
        .run(&[
            "containers",
            "logs",
            DEVICE,
            "4f5c1d2e3a4b",
            "--lines",
            "1001",
            "--hub",
            &hub.origin,
        ])
        .await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(hub.seen().is_empty());
}
