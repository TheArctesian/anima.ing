//! The changes of a bot through `anima code bot` (THR-262, THR-264, THR-268, THR-273, THR-279).

use serde_json::{Value, json};

use super::{BOT, PROJECT, REPOSITORY, TOKEN, bot, listed};
use crate::kit::fake_hub::{FakeHub, data, refusal};

#[tokio::test]
async fn thr_281_bot_make_sends_the_definition_and_says_the_terms_wait() {
    let hub = FakeHub::start().await;
    hub.answer("BotMake", data(json!({ "makeBot": bot("WAITING", 1) })));
    hub.operator(TOKEN)
        .run(&format!(
            "code bot make --name nightly --program claude-code --project {PROJECT} \
             --repository {REPOSITORY} --instructions 'Fix tests.' --at 03:00 --days mon,fri \
             --time-zone Europe/Berlin --json"
        ))
        .await
        .succeeds();
    let input = &hub.sent("BotMake")["input"];
    assert_eq!(input["schedule"]["days"], json!(["MONDAY", "FRIDAY"]));
    assert_eq!(input["workers"], 0);
    assert_eq!(input["program"], "claude_code");
}

#[tokio::test]
async fn thr_294_bot_make_takes_the_opened_issue_and_pull_request_events() {
    let hub = FakeHub::start().await;
    hub.answer("BotMake", data(json!({ "makeBot": bot("WAITING", 1) })));
    hub.operator(TOKEN)
        .run(&format!(
            "code bot make --name triage --program codex --project {PROJECT} \
             --repository {REPOSITORY} --instructions 'Triage it.' \
             --events issue-opened,pull-request-opened,mention --json"
        ))
        .await
        .succeeds();
    assert_eq!(
        hub.sent("BotMake")["input"]["events"],
        json!(["ISSUE_OPENED", "PULL_REQUEST_OPENED", "MENTION"])
    );
}

#[tokio::test]
async fn thr_281_bot_make_without_a_project_and_change_without_a_flag_are_usage_errors_before_the_hub()
 {
    let hub = FakeHub::start().await;
    for line in ["code bot make --name x", "code bot change nightly"] {
        hub.operator(TOKEN).run(line).await.exits(2);
    }
    assert_eq!(hub.operations(), Vec::<String>::new());
}

#[tokio::test]
async fn thr_273_bot_change_lays_the_flags_over_the_bot_with_its_revision() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotGet", data(json!({ "bot": bot("WAITING", 3) })));
    hub.answer("BotChange", data(json!({ "changeBot": bot("WAITING", 4) })));
    hub.operator(TOKEN)
        .run("code bot change nightly --workers 5")
        .await
        .succeeds();
    let asked = hub.sent("BotChange");
    assert_eq!(asked["revision"], 3);
    assert_eq!(asked["input"]["workers"], 5);
    assert_eq!(asked["input"]["name"], "nightly");
    assert_eq!(
        asked["input"]["instructions"],
        "Fix the failing tests.\nOpen a pull request."
    );
}

#[tokio::test]
async fn thr_279_bot_pause_and_resume_call_their_mutations() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotPause", data(json!({ "pauseBot": bot("PAUSED", 3) })));
    hub.answer("BotResume", data(json!({ "resumeBot": bot("ACTIVE", 3) })));
    for verb in ["pause", "resume"] {
        hub.operator(TOKEN)
            .run(&format!("code bot {verb} nightly"))
            .await
            .succeeds();
    }
    assert_eq!(hub.sent("BotPause")["id"], BOT);
    assert_eq!(hub.sent("BotResume")["id"], BOT);
}

#[tokio::test]
async fn thr_281_bot_stop_needs_yes_when_it_cannot_ask() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotStop", data(json!({ "stopBot": bot("ACTIVE", 3) })));
    let operator = hub.operator(TOKEN);
    let refused = operator.run("code bot stop nightly").await;
    assert_ne!(refused.code, 0, "{refused:?}");
    assert_eq!(hub.sent("BotStop"), Value::Null);
    operator.run("code bot stop nightly --yes").await.succeeds();
    assert_eq!(hub.sent("BotStop")["id"], BOT);
}

#[tokio::test]
async fn mcp_007_bot_delete_sends_the_typed_name_and_shows_the_hub_refusal() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer(
        "BotDelete",
        refusal("VALIDATION", "The name does not match."),
    );
    let run = hub
        .operator(TOKEN)
        .run("code bot delete nightly --confirm other")
        .await;
    assert_ne!(run.code, 0, "{run:?}");
    assert_eq!(hub.sent("BotDelete")["confirm"], "other");

    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotDelete", data(json!({ "deleteBot": BOT })));
    hub.operator(TOKEN)
        .run("code bot delete nightly --confirm nightly")
        .await
        .succeeds()
        .prints(&[BOT]);
}

/// R-771: "Who may ask" and the copies of sign-ins on the hub are for the person in the
/// Anima app or a browser only. The commands send nothing to the hub and say where to do it.
#[tokio::test]
async fn r_codev6i_askers_and_the_sign_ins_of_the_hub_refuse_on_the_command_line() {
    let hub = FakeHub::start().await;
    listed(&hub);
    for line in [
        "code bot askers nightly 42 43",
        "code bot askers nightly --none",
        "code bot sign-ins",
        "code bot remove-sign-in codex",
    ] {
        let run = hub.operator(TOKEN).run(line).await;
        assert_ne!(run.code, 0, "{run:?}");
        run.says("Only the person in the Anima app or a browser");
    }
    assert!(
        hub.operations().is_empty(),
        "the commands sent nothing to the hub"
    );
}

#[tokio::test]
async fn thr_273_bot_confirm_sends_the_revision_that_it_showed() {
    let hub = FakeHub::start().await;
    listed(&hub);
    hub.answer("BotGet", data(json!({ "bot": bot("WAITING", 3) })));
    hub.answer(
        "BotConfirm",
        data(json!({ "confirmBotTerms": bot("ACTIVE", 3) })),
    );
    hub.operator(TOKEN)
        .run("code bot confirm nightly --yes")
        .await
        .succeeds();
    let asked = hub.sent("BotConfirm");
    assert_eq!(
        (&asked["revision"], &asked["hubLoad"]),
        (&json!(3), &json!(false))
    );
}

#[tokio::test]
async fn thr_264_bot_change_on_hub_moves_the_bot_to_the_hub_and_keeps_the_global_hub_flag() {
    let hub = FakeHub::start().await;
    listed(&hub);
    let mut node = bot("WAITING", 3);
    node["place"] = json!({ "anyDevice": false, "deviceId": "device-1", "folder": "/srv/anima" });
    hub.answer("BotGet", data(json!({ "bot": node })));
    hub.answer("BotChange", data(json!({ "changeBot": bot("WAITING", 4) })));
    hub.operator(TOKEN)
        .run("code bot change nightly --on-hub")
        .await
        .succeeds();
    assert_eq!(hub.sent("BotChange")["input"]["place"], Value::Null);
}
