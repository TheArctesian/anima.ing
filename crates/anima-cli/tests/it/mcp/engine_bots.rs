//! The `bots` tool set (THR-281, MCP-002, MCP-007, MCP-008).

use serde_json::{Value, json};

use super::engine::{sent, structured, writing};
use super::session::{API_KEY, Desk, LOGIN_TOKEN, hub};
use crate::kit::fake_hub::{FakeHub, data, refusal};

const BOT: &str = "0190a000-0000-7000-b000-000000000001";
const PROJECT: &str = "0190a000-0000-7000-b000-000000000002";
const REPOSITORY: &str = "0190a000-0000-7000-b000-000000000003";

pub const TOOLS: [&str; 10] = [
    "anima_bot_list",
    "anima_bot_get",
    "anima_bot_triggers",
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
        "projectId": PROJECT, "repositoryId": REPOSITORY,
        "place": { "deviceId": null, "folder": null },
        "instructions": "Fix the failing tests.\nOpen a pull request.",
        "schedule": { "time": "03:00", "days": ["MONDAY"], "everyHours": null,
                      "timeZone": "Europe/Berlin" },
        "events": ["MENTION"], "askers": [{ "account": "42", "login": "octocat" }],
        "workers": 2, "workerCaution": 16, "state": state, "reason": null,
        "reasonUntil": null, "nextAt": null, "activeRun": null, "activeWorkers": 0,
        "skippedWhilePaused": 0, "terms": null, "hubLoadWarning": false,
        "revision": revision, "createdAt": "2026-12-08T10:00:00Z",
        "changedAt": "2026-12-08T10:00:00Z",
    })
}

fn listed(hub: &FakeHub) {
    hub.answer("BotList", data(json!({ "bots": [bot("WAITING", 3)] })));
}

#[tokio::test]
async fn thr_281_the_read_tools_are_listed_and_the_change_tools_wait_for_allow_write() {
    let hub = hub().await;
    let mut session = Desk::new().start(&hub, LOGIN_TOKEN, &[]).await.0;
    let names = session.tool_names().await;
    for read in &TOOLS[..3] {
        assert!(names.iter().any(|name| name == read), "{read}");
    }
    for change in &TOOLS[3..] {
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
    for name in names.iter().filter(|name| name.contains("bot")) {
        assert!(
            !banned.iter().any(|word| name.contains(word)),
            "{name} is on the list of exclusions of THR-281"
        );
    }
    let hub_roots = [
        "setBotAskers",
        "copyAgentSignInToHub",
        "removeHubAgentSignIn",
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

#[tokio::test]
async fn thr_262_bot_make_sends_the_definition_with_no_askers_and_no_workers_by_default() {
    let hub = hub().await;
    hub.answer("BotMake", data(json!({ "makeBot": bot("WAITING", 1) })));
    let mut session = writing(&hub, &Desk::new()).await;
    let answer = session
        .call(
            "anima_bot_make",
            json!({ "name": "nightly", "program": "claude_code", "projectId": PROJECT,
                    "repositoryId": REPOSITORY, "instructions": "Fix tests.",
                    "schedule": { "time": "03:00", "days": ["MONDAY", "FRIDAY"],
                                  "timeZone": "Europe/Berlin" } }),
        )
        .await;
    assert_eq!(structured(&answer)["bot"]["state"], "WAITING");
    let input = &sent(&hub, "BotMake")[0]["input"];
    assert_eq!(input["workers"], 0);
    assert_eq!(input["events"], json!([]));
    assert_eq!(input["schedule"]["days"], json!(["MONDAY", "FRIDAY"]));
    assert!(input.get("askers").is_none());
    session.finish().await;
}

#[tokio::test]
async fn thr_262_bot_make_refuses_an_unknown_field_before_the_hub() {
    let hub = hub().await;
    let mut session = writing(&hub, &Desk::new()).await;
    let answer = session
        .call(
            "anima_bot_make",
            json!({ "name": "x", "program": "codex", "projectId": PROJECT,
                    "repositoryId": REPOSITORY, "instructions": "x", "askers": ["1"] }),
        )
        .await;
    assert_eq!(answer["isError"], true, "{answer}");
    assert_eq!(sent(&hub, "BotMake").len(), 0);
    session.finish().await;
}

#[tokio::test]
async fn thr_273_bot_change_lays_the_fields_over_the_bot_and_names_the_revision() {
    let hub = hub().await;
    listed(&hub);
    hub.answer("BotGet", data(json!({ "bot": bot("ACTIVE", 3) })));
    hub.answer("BotChange", data(json!({ "changeBot": bot("WAITING", 4) })));
    let mut session = writing(&hub, &Desk::new()).await;
    let answer = session
        .call(
            "anima_bot_change",
            json!({ "bot": "nightly", "workers": 5, "noSchedule": true }),
        )
        .await;
    assert_eq!(structured(&answer)["bot"]["revision"], 4);
    let asked = &sent(&hub, "BotChange")[0];
    assert_eq!(asked["revision"], 3);
    assert_eq!(asked["input"]["workers"], 5);
    assert_eq!(asked["input"]["schedule"], Value::Null);
    assert_eq!(asked["input"]["name"], "nightly");
    session.finish().await;
}

#[tokio::test]
async fn thr_262_bot_change_with_nothing_to_change_is_refused_before_the_hub() {
    let hub = hub().await;
    listed(&hub);
    hub.answer("BotGet", data(json!({ "bot": bot("ACTIVE", 3) })));
    let mut session = writing(&hub, &Desk::new()).await;
    let answer = session
        .call("anima_bot_change", json!({ "bot": "nightly" }))
        .await;
    assert_eq!(answer["isError"], true, "{answer}");
    assert_eq!(sent(&hub, "BotChange").len(), 0);
    session.finish().await;
}

#[tokio::test]
async fn thr_273_bot_confirm_sends_the_revision_the_agent_read() {
    let hub = hub().await;
    listed(&hub);
    hub.answer(
        "BotConfirm",
        data(json!({ "confirmBotTerms": bot("ACTIVE", 3) })),
    );
    let mut session = writing(&hub, &Desk::new()).await;
    let answer = session
        .call(
            "anima_bot_confirm",
            json!({ "bot": "nightly", "revision": 3 }),
        )
        .await;
    assert_eq!(structured(&answer)["bot"]["state"], "ACTIVE");
    let asked = &sent(&hub, "BotConfirm")[0];
    assert_eq!(
        (&asked["revision"], &asked["hubLoad"]),
        (&json!(3), &json!(false))
    );
    session.finish().await;
}

#[tokio::test]
async fn thr_279_bot_pause_resume_and_stop_call_their_mutations() {
    let hub = hub().await;
    listed(&hub);
    hub.answer("BotPause", data(json!({ "pauseBot": bot("PAUSED", 3) })));
    hub.answer("BotResume", data(json!({ "resumeBot": bot("ACTIVE", 3) })));
    hub.answer("BotStop", data(json!({ "stopBot": bot("ACTIVE", 3) })));
    let mut session = writing(&hub, &Desk::new()).await;
    for (tool, key) in [
        ("anima_bot_pause", "BotPause"),
        ("anima_bot_resume", "BotResume"),
        ("anima_bot_stop", "BotStop"),
    ] {
        let answer = session.call(tool, json!({ "bot": "nightly" })).await;
        assert_eq!(structured(&answer)["bot"]["id"], BOT, "{tool}");
        assert_eq!(sent(&hub, key)[0]["id"], BOT, "{tool}");
    }
    session.finish().await;
}

#[tokio::test]
async fn thr_281_bot_stop_and_delete_are_destructive_and_pause_is_not() {
    let hub = hub().await;
    let mut session = writing(&hub, &Desk::new()).await;
    let listed = session.request("tools/list", json!({})).await;
    let tools = listed["tools"].as_array().expect("tools");
    let hints = |name: &str| {
        tools
            .iter()
            .find(|tool| tool["name"] == name)
            .map(|tool| tool["annotations"].clone())
            .expect("the tool is listed")
    };
    assert_eq!(hints("anima_bot_stop")["destructiveHint"], true);
    assert_eq!(hints("anima_bot_delete")["destructiveHint"], true);
    assert_eq!(hints("anima_bot_pause")["destructiveHint"], false);
    assert_eq!(hints("anima_bot_list")["readOnlyHint"], true);
    session.finish().await;
}

#[tokio::test]
async fn mcp_007_bot_delete_needs_the_exact_name_and_the_hub_makes_the_check() {
    let hub = hub().await;
    listed(&hub);
    hub.answer("BotDelete", data(json!({ "deleteBot": BOT })));
    let mut session = writing(&hub, &Desk::new()).await;
    let refused = session
        .call(
            "anima_bot_delete",
            json!({ "bot": "nightly", "confirm": "night" }),
        )
        .await;
    assert_eq!(refused["isError"], true, "{refused}");
    assert_eq!(sent(&hub, "BotDelete").len(), 0);
    let done = session
        .call(
            "anima_bot_delete",
            json!({ "bot": "nightly", "confirm": "nightly" }),
        )
        .await;
    assert_eq!(structured(&done)["deleted"], BOT);
    assert_eq!(sent(&hub, "BotDelete")[0]["confirm"], "nightly");
    session.finish().await;
}

#[tokio::test]
async fn thr_262_a_hub_refusal_of_a_change_reaches_the_agent_as_an_error() {
    let hub = hub().await;
    listed(&hub);
    hub.answer(
        "BotPause",
        refusal("FORBIDDEN", "A read key cannot change a bot."),
    );
    let mut session = writing(&hub, &Desk::new()).await;
    let answer = session
        .call("anima_bot_pause", json!({ "bot": "nightly" }))
        .await;
    assert_eq!(answer["isError"], true, "{answer}");
    session.finish().await;
}
