//! The change tools of the `bots` tool set (THR-262, THR-273, THR-279, MCP-007).

use serde_json::{Value, json};

use super::{BOT, PROJECT, REPOSITORY, bot, listed};
use crate::kit::fake_hub::{data, refusal};
use crate::mcp::engine::{sent, structured, writing};
use crate::mcp::session::{Desk, hub};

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
async fn thr_294_bot_make_takes_the_opened_issue_and_pull_request_events() {
    let hub = hub().await;
    hub.answer("BotMake", data(json!({ "makeBot": bot("WAITING", 1) })));
    let mut session = writing(&hub, &Desk::new()).await;
    session
        .call(
            "anima_bot_make",
            json!({ "name": "triage", "program": "codex", "projectId": PROJECT,
                    "repositoryId": REPOSITORY, "instructions": "Triage it.",
                    "events": ["ISSUE_OPENED", "PULL_REQUEST_OPENED"] }),
        )
        .await;
    let input = &sent(&hub, "BotMake")[0]["input"];
    assert_eq!(
        input["events"],
        json!(["ISSUE_OPENED", "PULL_REQUEST_OPENED"])
    );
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

#[tokio::test]
async fn thr_291_bot_make_and_change_take_any_device_and_refuse_it_with_a_place() {
    let hub = hub().await;
    hub.answer("BotMake", data(json!({ "makeBot": bot("WAITING", 1) })));
    listed(&hub);
    let mut node = bot("ACTIVE", 3);
    node["place"] = json!({ "anyDevice": false, "deviceId": "device-1", "folder": "/srv/app" });
    hub.answer("BotGet", data(json!({ "bot": node })));
    hub.answer("BotChange", data(json!({ "changeBot": bot("WAITING", 4) })));
    let mut session = writing(&hub, &Desk::new()).await;
    session
        .call(
            "anima_bot_make",
            json!({ "name": "nightly", "program": "codex", "projectId": PROJECT,
                    "repositoryId": REPOSITORY, "instructions": "Fix tests.",
                    "anyDevice": true, "events": ["MENTION"] }),
        )
        .await;
    let made = &sent(&hub, "BotMake")[0]["input"];
    assert_eq!(made["anyDevice"], true, "{made}");
    assert!(made["place"].is_null(), "{made}");
    let both = session
        .call(
            "anima_bot_change",
            json!({ "bot": "nightly", "anyDevice": true, "onHub": true }),
        )
        .await;
    assert_eq!(both["isError"], true, "{both}");
    assert_eq!(sent(&hub, "BotChange").len(), 0);
    session
        .call(
            "anima_bot_change",
            json!({ "bot": "nightly", "anyDevice": true }),
        )
        .await;
    let changed = &sent(&hub, "BotChange")[0]["input"];
    assert_eq!(changed["anyDevice"], true, "{changed}");
    assert!(changed["place"].is_null(), "{changed}");
    session.finish().await;
}
