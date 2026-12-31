//! The two workstream tools of the `bots` set (WKS-030): they read, and no tool changes one.

use serde_json::{Value, json};

use super::engine::{structured, writing};
use super::session::{API_KEY, Desk, LOGIN_TOKEN, hub};
use crate::kit::fake_hub::data;

const STREAM: &str = "0190a000-0000-7000-c000-000000000001";

fn stream() -> Value {
    json!({
        "id": STREAM, "revision": 3, "name": "Billing", "state": "ACTIVE", "level": "WORK",
        "brief": { "purpose": format!("Move the invoices.\n{}", "x".repeat(600)),
                   "notPartOfIt": "", "finishedWhen": "", "openQuestions": "" },
        "projectIds": ["p-1"], "leadBotId": null, "merges": [], "atOnce": 2, "review": true,
        "mergesOwnChecks": false, "readsEveryone": false,
        "pieces": [{
            "id": "w-1", "title": "Move", "description": "", "finishLine": "",
            "state": "WAITS_FOR_YOU", "wait": "MERGE", "notes": [], "serves": null,
            "waitsFor": [], "repositoryId": null, "threadIds": [], "pullRequestNumber": 7,
            "issueNumber": null, "mergedSha": null, "createdByLead": true,
            "dropProposed": "The shop has them.",
            "changedAt": "2026-12-28T10:00:00Z" }],
        "decisions": [{ "id": "q-1", "revision": 1, "question": "Which numbers?",
            "options": ["Keep them", "New ones"], "recommendation": null, "answer": null,
            "reason": null, "byLead": false, "pieceIds": ["w-1"],
            "askedAt": "2026-12-28T10:00:00Z", "decidedAt": null }],
        "summary": format!("Ready.\n{}", "y".repeat(600)), "summaryAt": "2026-12-28T10:00:00Z",
        "createdAt": "2026-12-28T10:00:00Z", "changedAt": "2026-12-28T10:00:00Z",
    })
}

#[tokio::test]
async fn wks_030_the_two_tools_only_read_for_each_token() {
    let hub = hub().await;
    let tools = ["anima_workstream_get", "anima_workstream_list"];
    let of_streams = |names: Vec<String>| {
        let mut found: Vec<String> = names.into_iter().collect();
        found.retain(|name| name.contains("workstream") || name.contains("stream_"));
        found.sort();
        found
    };
    let mut session = writing(&hub, &Desk::new()).await;
    assert_eq!(of_streams(session.tool_names().await), tools);
    session.finish().await;
    let mut session = Desk::new().start(&hub, API_KEY, &["--read-only"]).await.0;
    assert_eq!(of_streams(session.tool_names().await), tools);
    session.finish().await;
}

#[tokio::test]
async fn wks_030_the_list_counts_and_the_get_gives_the_brief_with_its_lines() {
    let hub = hub().await;
    let list = json!({ "workstreams": [stream()] });
    hub.answer("WorkstreamList", data(list));
    hub.answer("WorkstreamGet", data(json!({ "workstream": stream() })));
    let mut session = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await.0;
    let listed = session.call("anima_workstream_list", json!({})).await;
    let row = structured(&listed)["workstreams"][0].clone();
    assert_eq!(row["pieces"], 1, "{listed}");
    assert_eq!(row["waitForPerson"], 2, "the piece and the question");
    assert!(row.get("brief").is_none(), "{row}");

    let arguments = json!({ "workstream": "Billing" });
    let got = session.call("anima_workstream_get", arguments).await;
    let got = structured(&got).clone();
    assert_eq!(got["workstream"]["id"], STREAM, "{got}");
    assert_eq!(got["pieces"][0]["wait"], "MERGE");
    assert_eq!(got["decisions"][0]["question"], "Which numbers?");
    assert_eq!(got["brief"][0]["part"], "purpose");
    let body = got["brief"][0]["body"].as_str().unwrap();
    assert!(body.starts_with("Move the invoices.\nxxx"), "{body}");
    assert!(body.ends_with('x'), "the whole purpose: {body}");
    assert_eq!(got["pieces"][0]["dropProposed"], "The shop has them.");
    let summary = got["summary"][0]["body"].as_str().unwrap();
    assert!(summary.starts_with("Ready.\nyyy"), "{summary}");
    assert!(
        summary.ends_with('y'),
        "the whole summary of the lead: {summary}"
    );
    session.finish().await;
}

#[tokio::test]
async fn wks_030_an_unknown_workstream_names_the_list_tool() {
    let hub = hub().await;
    hub.answer("WorkstreamList", data(json!({ "workstreams": [] })));
    let mut session = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await.0;
    let arguments = json!({ "workstream": "Nobody" });
    let refused = session.call("anima_workstream_get", arguments).await;
    let words = refused.to_string();
    assert!(words.contains("anima_workstream_list"), "{words}");
    session.finish().await;
}
