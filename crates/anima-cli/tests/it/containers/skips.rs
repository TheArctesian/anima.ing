//! HOST-056: `anima containers skip`, `unskip` and `skipped`, and the MCP tools of the skip of one
//! update, against the scripted hub (task H319, CMD-030).

use serde_json::{Value, json};

use super::{APP, DEVICE, TOKEN};
use crate::kit::Anima;
use crate::kit::fake_hub::{FakeHub, data, refusal};
use crate::mcp::session::{API_KEY, Desk, assert_protocol_only, hub};

const NEWER: &str = "sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";
const SUBJECT: &str = "docker.io/freikin/dawarich:latest";

fn updates() -> Value {
    json!({ "containerImageUpdates": [
        { "containerId": APP, "container": "dawarich_app", "image": "freikin/dawarich:latest",
          "state": "NEWER_IMAGE", "reason": null, "localDigest": null, "registryDigest": NEWER }
    ] })
}

fn skip(kind: &str, subject: &str, skipped: &str) -> Value {
    json!({ "deviceId": DEVICE, "kind": kind, "subject": subject, "skipped": skipped,
            "skippedAt": "2026-12-20T09:00:00+00:00" })
}

async fn anima(hub: &FakeHub, words: &[&str]) -> crate::kit::Outcome {
    let mut line: Vec<&str> = words.to_vec();
    line.extend(["--hub", &hub.origin]);
    Anima::new().with("ANIMA_TOKEN", TOKEN).run(&line).await
}

#[tokio::test]
async fn host_056_containers_skip_skips_the_newer_digest_that_the_updates_give() {
    let hub = FakeHub::start().await;
    hub.answer("ContainerUpdateList", data(updates()));
    let made = skip("IMAGE_DIGEST", SUBJECT, NEWER);
    hub.answer("UpdateSkip", data(json!({ "skipUpdate": made })));
    let run = anima(
        &hub,
        &["containers", "skip", DEVICE, "freikin/dawarich:latest"],
    )
    .await;
    assert_eq!(run.code, 0, "{run:?}");
    assert!(
        run.stdout.contains(NEWER) && run.stdout.contains(SUBJECT),
        "{run:?}"
    );
    assert!(run.stderr.contains("listed again"), "{run:?}");
    assert_eq!(
        hub.sent("UpdateSkip"),
        json!({ "target": { "deviceId": DEVICE, "kind": "IMAGE_DIGEST",
                            "subject": "freikin/dawarich:latest" }, "skipped": NEWER })
    );
}

#[tokio::test]
async fn host_056_an_entry_is_skipped_at_the_version_given_and_an_image_with_no_newer_digest_is_not_found()
 {
    let hub = FakeHub::start().await;
    let made = skip("ENTRY_VERSION", "jellyfin", "10.10.4");
    hub.answer("UpdateSkip", data(json!({ "skipUpdate": made.clone() })));
    let words = [
        "containers",
        "skip",
        DEVICE,
        "jellyfin",
        "--entry",
        "--skipped",
        "10.10.4",
    ];
    let run = anima(&hub, &[&words[..], &["--json"]].concat()).await;
    assert_eq!(run.code, 0, "{run:?}");
    assert_eq!(run.json(), made);
    assert_eq!(hub.sent("UpdateSkip")["target"]["kind"], "ENTRY_VERSION");

    hub.answer("ContainerUpdateList", data(updates()));
    let run = anima(&hub, &["containers", "skip", DEVICE, "postgres:17"]).await;
    assert_ne!(run.code, 0, "{run:?}");
    assert!(run.stderr.contains("anima containers updates"), "{run:?}");
    assert_eq!(
        hub.operations()
            .iter()
            .filter(|op| *op == "UpdateSkip")
            .count(),
        1
    );
}

#[tokio::test]
async fn host_056_containers_unskip_says_whether_a_skip_was_taken_back() {
    let hub = FakeHub::start().await;
    hub.answer("UpdateUnskip", data(json!({ "unskipUpdate": true })))
        .answer("UpdateUnskip", data(json!({ "unskipUpdate": false })))
        .answer("UpdateUnskip", data(json!({ "unskipUpdate": true })));
    let run = anima(&hub, &["containers", "unskip", DEVICE, SUBJECT]).await;
    assert_eq!(run.stdout.trim(), "The update is listed again.", "{run:?}");
    let run = anima(&hub, &["containers", "unskip", DEVICE, SUBJECT]).await;
    assert_eq!(run.stdout.trim(), "No skip of this update.", "{run:?}");
    let run = anima(&hub, &["containers", "unskip", DEVICE, SUBJECT, "--json"]).await;
    assert_eq!(run.json(), json!({ "unskipped": true }));
    assert_eq!(
        hub.sent("UpdateUnskip"),
        json!({ "target": { "deviceId": DEVICE, "kind": "IMAGE_DIGEST", "subject": SUBJECT } })
    );
}

#[tokio::test]
async fn host_056_containers_skipped_lists_the_skips_and_says_the_refusal_of_the_hub() {
    let hub = FakeHub::start().await;
    let listed = json!([skip("IMAGE_DIGEST", SUBJECT, NEWER)]);
    hub.answer(
        "UpdateSkipList",
        data(json!({ "updateSkips": listed.clone() })),
    )
    .answer(
        "UpdateSkipList",
        data(json!({ "updateSkips": listed.clone() })),
    )
    .answer("UpdateSkipList", refusal("NOT_FOUND", "Device not found."));
    let run = anima(&hub, &["containers", "skipped", DEVICE]).await;
    let lines: Vec<&str> = run.stdout.lines().collect();
    assert!(lines[0].starts_with("KIND"), "{run:?}");
    assert!(
        lines[1].starts_with("image digest") && lines[1].contains(SUBJECT),
        "{run:?}"
    );
    let run = anima(&hub, &["containers", "skipped", DEVICE, "--json"]).await;
    assert_eq!(run.json(), listed);
    let run = anima(&hub, &["containers", "skipped", DEVICE, "--json"]).await;
    assert_ne!(run.code, 0, "{run:?}");
    assert_eq!(run.error()["code"], "NOT_FOUND");
}

#[tokio::test]
async fn host_056_the_skip_tools_change_only_a_record_of_the_hub() {
    let hub = hub().await;
    hub.answer("ContainerUpdateList", data(updates()));
    let made = skip("IMAGE_DIGEST", SUBJECT, NEWER);
    hub.answer("UpdateSkip", data(json!({ "skipUpdate": made.clone() })))
        .answer(
            "UpdateSkipList",
            data(json!({ "updateSkips": [made.clone()] })),
        )
        .answer("UpdateUnskip", data(json!({ "unskipUpdate": true })));
    let desk = Desk::new();
    desk.save_permissions(&hub.origin, &json!({ "read": "allow", "change": "allow" }));
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let target = json!({ "device": DEVICE, "subject": "freikin/dawarich:latest" });
    let called = session
        .call("anima_container_update_skip", target.clone())
        .await;
    assert_eq!(called["isError"], false, "{called}");
    assert_eq!(called["structuredContent"]["skip"], made);
    let called = session
        .call("anima_container_update_skips", json!({ "device": DEVICE }))
        .await;
    assert_eq!(called["structuredContent"]["count"], 1, "{called}");
    let called = session.call("anima_container_update_unskip", target).await;
    assert_eq!(called["structuredContent"]["unskipped"], true, "{called}");
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}

#[tokio::test]
async fn host_056_the_skip_change_tools_are_off_until_the_operator_allows_change_tools() {
    let hub = hub().await;
    let desk = Desk::new();
    let (mut session, _) = desk.start(&hub, API_KEY, &[]).await;
    let names = session.tool_names().await;
    assert!(
        names
            .iter()
            .any(|name| name == "anima_container_update_skips")
    );
    assert!(
        !names
            .iter()
            .any(|name| name == "anima_container_update_skip")
    );
    assert!(
        !names
            .iter()
            .any(|name| name == "anima_container_update_unskip")
    );
    let (printed, stderr) = session.finish().await;
    assert_protocol_only(&printed, &stderr, API_KEY);
}
