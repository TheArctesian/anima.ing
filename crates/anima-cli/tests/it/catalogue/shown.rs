//! Task H288 (OD-HOST-127): `anima catalogue install` prints each generated value that the hub
//! shows one time, with its label, and the tool `anima_catalogue_install` never returns one.

use serde_json::{Value, json};

use super::{DEVICE, anima};
use crate::kit::fake_hub::{FakeHub, data};
use crate::mcp::session::{API_KEY, Desk, assert_protocol_only, hub};

const VALUE: &str = "5f0c9a1be2d34c7a8f6e1d2c3b4a59687f0e1d2c3b4a5968";
const LABEL: &str = "API key for apps that call it";

fn installed() -> Value {
    data(json!({ "installCatalogueEntry": {
        "refusal": null, "reason": null, "needsOpenToNetwork": false,
        "apply": { "id": "0190a000-0000-7000-8003-000000000003",
                   "applicationId": "0190a000-0000-7000-8004-000000000004", "state": "queued" },
        "shownOnce": [{ "variable": "QDRANT_API_KEY", "label": LABEL, "value": VALUE }] } }))
}

#[tokio::test]
async fn h288_catalogue_install_prints_each_value_once_with_its_label() {
    let hub = FakeHub::start().await;
    hub.answer("CatalogueInstallAsk", installed());
    let run = anima(
        &hub,
        &["catalogue", "install", "qdrant", "--device", DEVICE],
    )
    .await;
    assert_eq!(run.code, 0, "{run:?}");
    let line = format!("{LABEL}: {VALUE}");
    assert_eq!(run.stdout.matches(VALUE).count(), 1, "{}", run.stdout);
    assert!(
        run.stdout.lines().any(|found| found == line),
        "{}",
        run.stdout
    );
    assert!(
        run.stderr.contains("not show these values again"),
        "{}",
        run.stderr
    );
    assert!(!run.stderr.contains(VALUE), "{}", run.stderr);
}

#[tokio::test]
async fn h288_the_install_tool_never_returns_a_shown_value() {
    let hub = hub().await;
    hub.answer("CatalogueInstallAsk", installed());
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &["--allow-write"]).await;
    let asked = session
        .call(
            "anima_catalogue_install",
            json!({ "id": "qdrant", "device": DEVICE }),
        )
        .await;
    assert_eq!(asked["isError"], false, "{asked}");
    assert!(
        asked["structuredContent"]["apply"]["id"].is_string(),
        "{asked}"
    );
    assert!(!asked.to_string().contains(VALUE), "{asked}");
    assert!(!asked.to_string().contains("shownOnce"), "{asked}");
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, VALUE);
    assert_protocol_only(&printed, &stderr, API_KEY);
}
