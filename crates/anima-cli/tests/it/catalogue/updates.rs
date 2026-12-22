//! HOST-065, HOST-066, HOST-068 and HOST-057: `anima catalogue updates`, `anima catalogue diff`,
//! the deprecation in `anima catalogue show`, and their MCP tools, against the scripted hub (tasks
//! H317 and H320, CMD-030).

use serde_json::{Value, json};

use super::{DEVICE, TOKEN, described};
use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data, refusal};
use crate::mcp::session::{API_KEY, Desk, assert_protocol_only, hub};

const APPLICATION: &str = "0190a000-0000-7000-8003-000000000001";
const DIFF: &str = "--- installed/compose.yaml\n+++ offered/compose.yaml\n@@ -1,3 +1,3 @@\n \
    services:\n   app:\n-    image: example/app@sha256:0\n+    image: example/app@sha256:1\n";

fn application(state: &str, update: Value) -> Value {
    json!({ "applicationId": APPLICATION, "entryId": "dawarich", "name": "Dawarich",
            "version": "1.22.0", "revision": 1, "installedAt": "2026-12-20T09:00:00+00:00",
            "state": state, "deprecated": null, "update": update })
}

fn update() -> Value {
    json!({ "version": "1.23.0", "revision": 1,
            "notes": [{ "version": "1.23.0", "note": "The database moves to PostgreSQL 17." }],
            "changes": [{ "file": "compose.yaml", "diff": DIFF }] })
}

fn listed(applications: &[Value]) -> Value {
    data(json!({ "catalogueApplications": applications }))
}

async fn anima(hub: &FakeHub, words: &[&str]) -> crate::kit::Outcome {
    let mut line: Vec<&str> = words.to_vec();
    line.extend(["--hub", &hub.origin]);
    Anima::new().with("ANIMA_TOKEN", TOKEN).run(&line).await
}

#[tokio::test]
async fn host_065_catalogue_updates_lists_each_state_and_the_line_of_an_entry_that_left() {
    let hub = FakeHub::start().await;
    let mut gone = application("LEFT_CATALOGUE", Value::Null);
    gone["entryId"] = json!("gone");
    let mut deprecated = application("UP_TO_DATE", Value::Null);
    deprecated["deprecated"] = json!({ "note": "The project stopped.",
        "replacement": { "id": "immich", "name": "Immich" } });
    let found = [application("UPDATE", update()), deprecated, gone];
    hub.answer("CatalogueUpdates", listed(&found))
        .answer("CatalogueUpdates", listed(&found))
        .answer(
            "CatalogueUpdates",
            refusal("NOT_FOUND", "No device has this ID."),
        );
    let run = anima(&hub, &["catalogue", "updates", DEVICE]).await;
    assert_eq!(run.code, 0, "{run:?}");
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(lines[0].starts_with("APPLICATION"), "{run:?}");
    assert!(
        lines[1].contains("update") && lines[1].contains("1.23.0 (revision 1)"),
        "{run:?}"
    );
    assert!(
        lines[2].contains("Deprecated: The project stopped. Use immich."),
        "{run:?}"
    );
    assert!(
        lines[3].contains("No longer in the catalogue. It keeps running"),
        "{run:?}"
    );
    assert!(run.stderr.contains("anima catalogue diff"), "{run:?}");
    assert_eq!(hub.sent("CatalogueUpdates"), json!({ "deviceId": DEVICE }));
    let run = anima(&hub, &["catalogue", "updates", DEVICE, "--json"]).await;
    assert_eq!(run.json(), json!(found));
    let run = anima(&hub, &["catalogue", "updates", DEVICE, "--json"]).await;
    assert_ne!(run.code, 0, "{run:?}");
    assert_eq!(run.error()["code"], "NOT_FOUND");
}

#[tokio::test]
async fn host_068_catalogue_diff_prints_the_notes_and_the_unified_diff_of_the_recipe() {
    let hub = FakeHub::start().await;
    let found = [application("SKIPPED", update())];
    hub.answer("CatalogueUpdates", listed(&found))
        .answer("CatalogueUpdates", listed(&found))
        .answer(
            "CatalogueUpdates",
            listed(&[application("UP_TO_DATE", Value::Null)]),
        )
        .answer("CatalogueUpdates", listed(&found));
    let run = anima(&hub, &["catalogue", "diff", DEVICE, "dawarich"]).await;
    assert_eq!(run.code, 0, "{run:?}");
    let expected = format!(
        "Dawarich 1.22.0 to 1.23.0\n\nVersion 1.23.0: The database moves to PostgreSQL 17.\n\n{DIFF}"
    );
    assert_eq!(run.stdout, expected, "{run:?}");
    let run = anima(&hub, &["catalogue", "diff", DEVICE, APPLICATION, "--json"]).await;
    assert_eq!(run.json(), found[0]);
    let run = anima(&hub, &["catalogue", "diff", DEVICE, "dawarich"]).await;
    assert_eq!(
        run.stdout.trim(),
        "No update: Dawarich is up to date.",
        "{run:?}"
    );
    let run = anima(&hub, &["catalogue", "diff", DEVICE, "jellyfin"]).await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(run.stderr.contains("anima catalogue updates"), "{run:?}");
}

#[tokio::test]
async fn host_065_catalogue_show_gives_the_revision_and_the_replacement_of_a_deprecated_entry() {
    let hub = FakeHub::start().await;
    let mut entry = described();
    entry["catalogueEntry"]["deprecated"] =
        json!({ "note": "Use the newer server.", "replacement": { "id": "postgresql-18" } });
    hub.answer("CatalogueShow", data(entry));
    anima(&hub, &["catalogue", "show", "postgresql"])
        .await
        .prints(&["Use the newer server. Use postgresql-18 instead."]);
}

#[tokio::test]
async fn host_068_the_tools_read_the_updates_and_the_diff_and_change_nothing() {
    let hub = hub().await;
    let found = [application("UPDATE", update())];
    hub.answer("CatalogueUpdates", listed(&found))
        .answer("CatalogueUpdates", listed(&found));
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let called = session
        .call("anima_catalogue_updates", json!({ "device": DEVICE }))
        .await;
    assert_eq!(called["isError"], false, "{called}");
    assert_eq!(called["structuredContent"]["count"], 1, "{called}");
    let wanted = json!({ "device": DEVICE, "application": "dawarich" });
    let called = session.call("anima_catalogue_diff", wanted).await;
    let result = &called["structuredContent"];
    assert_eq!(
        result["diff"],
        DIFF.trim_end(),
        "the line breaks stay: {called}"
    );
    assert_eq!(result["files"], json!(["compose.yaml"]));
    assert_eq!(result["application"]["update"]["version"], "1.23.0");
    assert!(result["application"]["update"]["changes"].is_null());
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}
