//! The `bots` tool set (THR-281, MCP-002, MCP-007, MCP-008).

use serde_json::{Value, json};

use super::engine::{sent, structured, writing};
use super::session::{API_KEY, Desk, LOGIN_TOKEN, hub};
use crate::kit::fake_hub::{FakeHub, data};

const BOT: &str = "0190a000-0000-7000-b000-000000000001";
const PROJECT: &str = "0190a000-0000-7000-b000-000000000002";
pub const REPOSITORY: &str = "0190a000-0000-7000-b000-000000000003";

pub const TOOLS: [&str; 13] = [
    "anima_bot_list",
    "anima_bot_get",
    "anima_bot_triggers",
    "anima_bot_runs",
    "anima_bot_import_preview",
    "anima_bot_draft",
    "anima_bot_make",
    "anima_bot_change",
    "anima_bot_confirm",
    "anima_bot_pause",
    "anima_bot_resume",
    "anima_bot_stop",
    "anima_bot_delete",
];

fn bot(state: &str, revision: i64) -> Value {
    json!({
        "id": BOT, "name": "nightly", "handle": "@anima-nightly", "program": "claude_code",
        "projectId": PROJECT, "repositoryId": REPOSITORY, "account": null,
        "place": { "anyDevice": false, "deviceId": null, "folder": null },
        "instructions": "Fix the failing tests.\nOpen a pull request.",
        "schedule": { "time": "03:00", "days": ["MONDAY"], "everyHours": null,
                      "timeZone": "Europe/Berlin" },
        "events": ["MENTION"], "askers": [{ "account": "42", "login": "octocat" }],
        "workers": 2, "workerCaution": 16, "state": state, "reason": null,
        "reasonUntil": null, "nextAt": null, "activeRun": null, "activeWorkers": 0,
        "skippedWhilePaused": 0, "pauseCause": null, "pauseReason": null, "terms": null, "hubLoadWarning": false,
        "revision": revision, "createdAt": "2026-12-08T10:00:00Z",
        "changedAt": "2026-12-08T10:00:00Z",
    })
}

fn listed(hub: &FakeHub) {
    hub.answer("BotList", data(json!({ "bots": [bot("WAITING", 3)] })));
}

mod accounts;
mod changes;
mod draft;
mod import;
mod runner;
mod runs;

#[tokio::test]
async fn thr_281_a_read_only_agent_gets_the_read_tools_and_not_the_change_tools() {
    let hub = hub().await;
    let mut session = Desk::new()
        .start(&hub, LOGIN_TOKEN, &["--read-only"])
        .await
        .0;
    let names = session.tool_names().await;
    for read in &TOOLS[..6] {
        assert!(names.iter().any(|name| name == read), "{read}");
    }
    for change in &TOOLS[6..] {
        assert!(!names.iter().any(|name| name == change), "{change}");
    }
    session.finish().await;

    let mut session = writing(&hub, &Desk::new()).await;
    let names = session.tool_names().await;
    for tool in TOOLS {
        assert!(names.iter().any(|name| name == tool), "{tool}");
    }
    session.finish().await;
}

#[tokio::test]
async fn thr_262_an_api_key_of_write_scope_lists_the_bot_change_tools() {
    let hub = hub().await;
    let mut session = Desk::new().start(&hub, API_KEY, &["--allow-write"]).await.0;
    let names = session.tool_names().await;
    for tool in TOOLS {
        assert!(names.iter().any(|name| name == tool), "{tool}");
    }
    session.finish().await;
}

#[tokio::test]
async fn thr_281_no_tool_answers_a_run_changes_who_may_ask_or_touches_a_sign_in() {
    let hub = hub().await;
    let mut session = writing(&hub, &Desk::new()).await;
    let names = session.tool_names().await;
    let banned = [
        "askers", "approve", "answer", "sign_in", "signin", "bot_run",
    ];
    // `anima_bot_runs` only reads the runs (TH234); no tool starts one.
    let bots = |name: &&String| name.contains("bot") && *name != "anima_bot_runs";
    for name in names.iter().filter(bots) {
        assert!(
            !banned.iter().any(|word| name.contains(word)),
            "{name} is on the list of exclusions of THR-281"
        );
    }
    for name in &names {
        assert!(
            !name.contains("sign_in") && !name.contains("signin"),
            "{name} touches a sign-in"
        );
    }
    let hub_roots = [
        "setBotAskers",
        "copyAgentSignInToHub",
        "agentSignInSources",
        "removeHubAgentSignIn",
        "hubAgentSignIn",
        "replyHubAgentSignIn",
        "addHubAgentAccountKey",
    ];
    session.call("anima_bot_list", json!({})).await;
    for seen in hub.seen() {
        assert!(!hub_roots.iter().any(|root| seen.query.contains(root)));
    }
    session.finish().await;
}

#[tokio::test]
async fn thr_281_bot_list_and_get_return_the_bot_and_its_instructions_apart() {
    let hub = hub().await;
    listed(&hub);
    hub.answer("BotGet", data(json!({ "bot": bot("WAITING", 3) })));
    let mut session = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await.0;
    let list = session.call("anima_bot_list", json!({})).await;
    assert_eq!(structured(&list)["bots"][0]["handle"], "@anima-nightly");
    assert!(structured(&list)["bots"][0].get("instructions").is_none());
    let got = session
        .call("anima_bot_get", json!({ "bot": "nightly" }))
        .await;
    let result = structured(&got);
    assert_eq!(
        result["instructions"],
        "Fix the failing tests.\nOpen a pull request."
    );
    assert!(result["bot"].get("instructions").is_none());
    assert_eq!(sent(&hub, "BotGet")[0]["id"], BOT);
    session.finish().await;
}

#[tokio::test]
async fn thr_281_bot_get_says_what_to_call_for_an_unknown_bot() {
    let hub = hub().await;
    listed(&hub);
    let mut session = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await.0;
    let answer = session
        .call("anima_bot_get", json!({ "bot": "nobody" }))
        .await;
    assert_eq!(answer["isError"], true, "{answer}");
    let text = answer["content"][0]["text"].as_str().unwrap_or_default();
    assert!(text.contains("anima_bot_list"), "{text}");
    session.finish().await;
}

#[tokio::test]
async fn thr_281_bot_triggers_pages_and_filters_by_outcome() {
    let hub = hub().await;
    listed(&hub);
    hub.answer(
        "BotTriggers",
        data(json!({ "botTriggers": {
            "nodes": [{ "id": "t-1", "kind": "MENTION", "reference": "issue#3",
                        "repositoryId": REPOSITORY, "author": "42", "authorLogin": "octocat",
                        "at": "2026-12-08T11:00:00Z", "outcome": "STARTED", "reason": null,
                        "thread": "thread-9" }],
            "pageInfo": { "hasNextPage": true, "endCursor": "c-2" } } })),
    );
    let mut session = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await.0;
    let answer = session
        .call(
            "anima_bot_triggers",
            json!({ "bot": "nightly", "outcome": "STARTED", "limit": 5 }),
        )
        .await;
    let result = structured(&answer);
    assert_eq!(result["triggers"][0]["thread"], "thread-9");
    assert_eq!(result["nextCursor"], "c-2");
    let asked = &sent(&hub, "BotTriggers")[0];
    assert_eq!(
        (&asked["outcome"], &asked["first"], &asked["bot"]),
        (&json!("STARTED"), &json!(5), &json!(BOT))
    );
    session.finish().await;
}
