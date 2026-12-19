//! CMD-020, CMD-026.

use serde_json::json;

use super::{LOGIN_TOKEN, SESSION, ended, session};
use crate::kit::fake_hub::{FakeHub, data, refusal};

fn page(next: Option<&str>) -> serde_json::Value {
    data(json!({ "sessions": {
        "edges": [
            { "cursor": "c-1", "node": session(None) },
            { "cursor": "c-2", "node": session(Some("HOST_KEY_MISMATCH")) },
        ],
        "pageInfo": { "hasNextPage": next.is_some(), "endCursor": next },
    }}))
}

#[tokio::test]
async fn cmd_020_session_list_prints_live_and_ended_sessions() {
    let hub = FakeHub::start().await;
    hub.answer("SessionList", page(Some("c-2")));
    let run = hub.operator(LOGIN_TOKEN).run("session list --live").await;
    run.succeeds();
    let header = run.stdout.lines().next().unwrap_or_default();
    assert!(header.starts_with("DEVICE"), "{run:?}");
    assert!(run.stdout.contains("live"), "{run:?}");
    assert!(run.stdout.contains("HOST_KEY_MISMATCH"), "{run:?}");
    run.says("--after c-2");
    assert_eq!(hub.seen()[0].variables["live"], true);
}

#[tokio::test]
async fn cmd_020_session_list_json_keeps_the_k1_field_names() {
    let hub = FakeHub::start().await;
    hub.answer("SessionList", page(None));
    let run = hub.operator(LOGIN_TOKEN).run("session list --json").await;
    run.succeeds();
    let sessions = run.json();
    assert_eq!(
        sessions["edges"][1]["node"]["endReason"],
        "HOST_KEY_MISMATCH"
    );
    assert_eq!(sessions["edges"][0]["node"]["clientAddr"], "10.10.0.5");
}

#[tokio::test]
async fn cmd_026_all_follows_every_page() {
    let hub = FakeHub::start().await;
    hub.answer("SessionList", page(Some("c-2")))
        .answer("SessionList", page(None));
    let run = hub
        .operator(LOGIN_TOKEN)
        .run("session list --all --json")
        .await;
    run.succeeds();
    assert_eq!(run.json()["edges"].as_array().map(Vec::len), Some(4));
    assert_eq!(hub.seen()[1].variables["after"], "c-2");
}

#[tokio::test]
async fn session_end_prints_the_ended_session() {
    let hub = FakeHub::start().await;
    hub.answer("SessionEnd", ended("OPERATOR"));
    let run = hub
        .operator(LOGIN_TOKEN)
        .run(&format!("session end {SESSION}"))
        .await;
    run.succeeds();
    assert!(run.stdout.contains("OPERATOR"), "{run:?}");
    assert_eq!(hub.seen()[0].variables["id"], SESSION);
}

#[tokio::test]
async fn session_end_refuses_what_is_not_an_id_and_keeps_the_hubs_codes() {
    let hub = FakeHub::start().await;
    let run = hub.operator(LOGIN_TOKEN).run("session end web-1").await;
    run.exits(2);
    assert_eq!(hub.operations(), Vec::<String>::new());
    hub.answer("SessionEnd", refusal("NOT_FOUND", "No such session."));
    let run = hub
        .operator(LOGIN_TOKEN)
        .run(&format!("session end {SESSION}"))
        .await;
    run.exits(3);
}

#[tokio::test]
async fn cmd_026_s4_all_stops_when_the_hub_repeats_its_cursor() {
    let hub = FakeHub::start().await;
    hub.answer("SessionList", page(Some("c-2")));
    let run = hub.operator(LOGIN_TOKEN).run("session list --all").await;
    run.exits(1);
    run.says("Stopped paging");
    assert_eq!(hub.seen().len(), 2, "one page, then the repeat");
}

#[tokio::test]
async fn cmd_026_c3_the_next_page_hint_keeps_the_filters() {
    let hub = FakeHub::start().await;
    hub.answer("SessionList", page(Some("c-2")));
    let device = "0190a000-0000-7000-8002-000000000001";
    let run = hub
        .operator(LOGIN_TOKEN)
        .run(&format!("session list --live --device {device}"))
        .await;
    assert!(
        run.stderr.contains(&format!(
            "anima session list --device {device} --live --limit 50 --after c-2"
        )),
        "{}",
        run.stderr
    );
}

fn measured() -> serde_json::Value {
    let mut node = session(None);
    node["protocol"] = json!("RDP");
    node["quality"] = json!({
        "hubRoundTripMs": 42.0, "gatewayRoundTripMs": 40.0, "processingLagMs": 5.0,
        "deviceRoundTripMs": null, "framesPerSecond": 29.0, "droppedFramesPerSecond": 1.0,
        "bytesPerSecond": 1_250_000.0, "path": "RELAYED", "network": "VPN", "relay": "fra",
        "reports": 12,
    });
    data(json!({ "sessions": {
        "edges": [{ "cursor": "c-1", "node": node }],
        "pageInfo": { "hasNextPage": false, "endCursor": null },
    }}))
}

#[tokio::test]
async fn cmd_043_session_list_shows_the_numbers_of_a_live_session_with_their_sources() {
    let hub = FakeHub::start().await;
    hub.answer("SessionList", measured());
    let run = hub.operator(LOGIN_TOKEN).run("session list").await;
    run.succeeds();
    assert!(run.stdout.contains("QUALITY"), "{run:?}");
    let numbers = "hub 42 ms, gateway 40 ms, lag 5 ms, device unknown, 29 fps, 1 dropped/s";
    assert!(run.stdout.contains(numbers), "{run:?}");
    assert!(
        run.stdout.contains("relayed through fra on the VPN"),
        "{run:?}"
    );
}

#[tokio::test]
async fn cmd_043_watch_json_streams_each_live_session_with_its_numbers() {
    let hub = FakeHub::start().await;
    hub.answer("SessionList", measured())
        .answer("SessionList", refusal("UNAVAILABLE", "The hub stops."));
    let run = hub
        .operator(LOGIN_TOKEN)
        .run("session list --watch --json")
        .await;
    let first: serde_json::Value =
        serde_json::from_str(run.stdout.lines().next().unwrap_or_default()).expect("a line");
    assert_eq!(first["quality"]["hubRoundTripMs"], 42.0, "{run:?}");
    assert_eq!(first["quality"]["path"], "RELAYED");
    assert_eq!(hub.seen()[0].variables["live"], true);
    assert_eq!(hub.seen().len(), 2, "asks again until the hub refuses");
}
