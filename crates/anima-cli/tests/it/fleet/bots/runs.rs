//! `anima code bot runs`: how each run of a bot ended (THR-296, TH234).

use serde_json::{Value, json};

use super::{BOT, TOKEN, listed, trigger};
use crate::kit::fake_hub::{FakeHub, data};

fn run(end: Option<(&str, &str)>) -> Value {
    json!({ "id": "run-1", "trigger": trigger("STARTED", &json!("thread-9")), "thread": "thread-9",
            "deviceId": null, "startedAt": "2026-12-08T11:00:00Z",
            "endedAt": end.map(|_| "2026-12-08T11:02:05Z"),
            "result": end.map(|(result, _)| result), "reason": end.map(|(_, reason)| reason) })
}

fn answers(hub: &FakeHub, nodes: &[Value], more: bool) {
    listed(hub);
    hub.answer(
        "BotRuns",
        data(json!({ "botRuns": { "nodes": nodes,
            "pageInfo": { "hasNextPage": more, "endCursor": "next-1" } } })),
    );
}

/// The cells of each line of a table.
fn cells(table: &str) -> Vec<Vec<&str>> {
    table.lines().map(row).collect()
}

fn row(line: &str) -> Vec<&str> {
    let cells = line.split("  ").map(str::trim);
    cells.filter(|cell| !cell.is_empty()).collect()
}

#[tokio::test]
async fn thr_296_bot_runs_shows_the_active_run_and_how_each_other_run_ended() {
    let hub = FakeHub::start().await;
    let mut lost = run(Some(("LOST", "NODE_UNAVAILABLE")));
    lost["deviceId"] = json!("device-7");
    lost["thread"] = Value::Null;
    lost["trigger"] = Value::Null;
    lost["endedAt"] = json!("2026-12-08T13:05:59Z");
    let nodes = [run(None), run(Some(("SUCCEEDED", "COMPLETED"))), lost];
    answers(&hub, &nodes, true);
    let shown = hub.operator(TOKEN).run("code bot runs nightly").await;
    shown.succeeds().says("--after next-1");
    let start = "2026-12-08T11:00:00Z";
    let expected = [
        [
            "STARTED",
            "RESULT",
            "REASON",
            "STARTED BY",
            "MACHINE",
            "DURATION",
            "THREAD",
        ],
        [
            start,
            "active",
            "-",
            "mention issue#3",
            "hub",
            "-",
            "thread-9",
        ],
        [
            start,
            "succeeded",
            "-",
            "mention issue#3",
            "hub",
            "2 min 5 s",
            "thread-9",
        ],
        [
            start,
            "lost",
            "the machine left the hub",
            "-",
            "device-7",
            "2 h 5 min",
            "-",
        ],
    ];
    assert_eq!(cells(&shown.stdout), expected, "{}", shown.stdout);
    let asked = hub.sent("BotRuns");
    assert_eq!(
        asked,
        json!({ "bot": BOT, "result": null, "first": 20, "after": null })
    );
}

#[tokio::test]
async fn thr_296_bot_runs_filters_by_result_and_goes_to_the_next_page() {
    let hub = FakeHub::start().await;
    answers(&hub, &[run(Some(("NOT_KNOWN", "NOT_RECORDED")))], false);
    let shown = (hub.operator(TOKEN))
        .run("code bot runs nightly --result not-known --first 5 --after next-1")
        .await;
    shown.succeeds().prints(&["not known"]);
    assert!(!shown.stderr.contains("--after"), "{}", shown.stderr);
    let asked = hub.sent("BotRuns");
    assert_eq!(
        asked,
        json!({ "bot": BOT, "result": "NOT_KNOWN", "first": 5, "after": "next-1" })
    );
}

#[tokio::test]
async fn thr_296_bot_runs_of_a_bot_with_no_run_prints_only_the_names_of_the_columns() {
    let hub = FakeHub::start().await;
    answers(&hub, &[], false);
    let shown = hub.operator(TOKEN).run("code bot runs nightly").await;
    shown.succeeds().prints(&["STARTED BY"]);
    assert_eq!(shown.stdout.lines().count(), 1, "{}", shown.stdout);
}

#[tokio::test]
async fn thr_296_bot_runs_json_is_the_k1_page() {
    let hub = FakeHub::start().await;
    let nodes = [run(None), run(Some(("FAILED", "TIMED_OUT")))];
    answers(&hub, &nodes, true);
    let shown = hub
        .operator(TOKEN)
        .run("code bot runs nightly --json")
        .await;
    let page = shown.succeeds().json();
    assert_eq!(page["nodes"], json!(nodes));
    assert_eq!(page["pageInfo"]["endCursor"], "next-1");
}

/// A word that a newer hub sends is shown, without its control characters.
#[tokio::test]
async fn thr_296_bot_runs_shows_a_new_word_of_the_hub_cleaned() {
    let hub = FakeHub::start().await;
    answers(&hub, &[run(Some(("PARKED", "NEW_\u{1b}[31mWORD")))], false);
    let shown = hub.operator(TOKEN).run("code bot runs nightly").await;
    shown.succeeds().prints(&["PARKED", "WORD"]);
    assert!(!shown.stdout.contains('\u{1b}'), "{}", shown.stdout);
}
