//! THR-341 to THR-349, task TH255, CMD-030: `anima code account`, and the account of a bot, of a
//! copied sign-in and of a session, against the scripted hub.

use serde_json::{Value, json};

use super::{TOKEN, bot, listed};
use crate::kit::fake_hub::{FakeHub, data};

const HOME: &str = "0190a000-0000-7000-b000-0000000000a1";
const WORK: &str = "0190a000-0000-7000-b000-0000000000a2";
const OTHER: &str = "0190a000-0000-7000-b000-0000000000a3";

fn account(id: &str, program: &str, label: &str) -> Value {
    let refused = id == WORK;
    json!({ "id": id, "program": program, "label": label, "kind": "HUB_SIGN_IN", "deviceId": null,
            "isDefault": id != WORK, "state": if refused { "NEEDS_SIGN_IN" } else { "WORKING" },
            "failure": if refused { json!("REFUSED") } else { Value::Null },
            "lastWorkedAt": "2026-12-31T10:00:00Z", "lastFailedAt": null, "testing": false,
            "addedAt": "2026-12-30T10:00:00Z", "signedInAt": "2026-12-30T10:00:00Z",
            "bots": ["nightly"] })
}

/// The hub holds two accounts of Claude Code, and one of Codex with the label of the first.
async fn hub() -> FakeHub {
    let hub = FakeHub::start().await;
    let accounts = [
        account(HOME, "claude_code", "Account 1"),
        account(WORK, "claude_code", "Work"),
        account(OTHER, "codex", "Account 1"),
    ];
    hub.answer(
        "AgentAccountList",
        data(json!({ "hubAgentAccounts": accounts })),
    );
    hub
}

/// The variables of the last request of `operation`.
fn last(hub: &FakeHub, operation: &str) -> Value {
    hub.seen()
        .into_iter()
        .rev()
        .find(|seen| seen.operation == operation)
        .map_or(Value::Null, |seen| seen.variables)
}

#[tokio::test]
async fn thr_349_account_list_shows_the_state_and_the_bots_of_each() {
    let hub = hub().await;
    let operator = hub.operator(TOKEN);
    operator
        .run("code account list --program claude_code")
        .await
        .succeeds()
        .prints(&["Work", "NEEDS_SIGN_IN (REFUSED)", "nightly", WORK]);
    assert_eq!(
        hub.sent("AgentAccountList"),
        json!({ "program": "claude_code" })
    );
}

#[tokio::test]
async fn thr_349_rename_and_default_take_a_label_or_an_id_and_the_default_asks() {
    let hub = hub().await;
    let renamed = account(WORK, "claude_code", "Team");
    hub.answer(
        "AgentAccountRename",
        data(json!({ "renameHubAgentAccount": renamed })),
    );
    hub.answer(
        "AgentAccountDefault",
        data(json!({ "setDefaultHubAgentAccount": renamed })),
    );
    let operator = hub.operator(TOKEN);
    operator
        .run("code account rename Work Team")
        .await
        .succeeds()
        .prints(&["Team"]);
    assert_eq!(
        hub.sent("AgentAccountRename"),
        json!({ "id": WORK, "label": "Team" })
    );
    let asked = operator.run("code account default Work").await;
    assert_ne!(asked.code, 0, "{asked:?}");
    asked.says("--yes");
    assert_eq!(hub.sent("AgentAccountDefault"), Value::Null);
    operator
        .run(&format!("code account default {WORK} --yes"))
        .await
        .succeeds();
    assert_eq!(hub.sent("AgentAccountDefault"), json!({ "id": WORK }));

    let two = operator.run("code account rename 'Account 1' Team").await;
    assert_ne!(two.code, 0, "{two:?}");
    two.says("two programs");
    let unknown = operator.run("code account rename Nobody Team").await;
    assert_ne!(unknown.code, 0, "{unknown:?}");
}

#[tokio::test]
async fn thr_347_account_test_waits_for_the_result_and_says_a_refusal() {
    let hub = hub().await;
    let started = |field: &str, value: Value| {
        let mut before = account(WORK, "claude_code", "Work");
        before["testing"] = json!(true);
        before[field] = value;
        data(json!({ "testHubAgentAccount": before }))
    };
    hub.answer("AgentAccountTest", started("testing", json!(true)))
        .answer("AgentAccountTest", started("testing", json!(true)))
        .answer(
            "AgentAccountTest",
            started("lastFailedAt", json!("2026-12-30T10:00:00Z")),
        )
        .answer("AgentAccountTest", started("lastWorkedAt", Value::Null));
    let operator = hub.operator(TOKEN);
    operator
        .run("code account test Work --no-wait")
        .await
        .succeeds();
    assert_eq!(hub.sent("AgentAccountTest"), json!({ "id": WORK }));

    let silent = operator.run("code account test Work").await;
    assert_ne!(silent.code, 0, "{silent:?}");
    silent.says("no answer about the account");
    let refused = operator.run("code account test Work").await;
    assert_ne!(refused.code, 0, "{refused:?}");
    refused.says("The vendor refused the account");
    operator.run("code account test Work").await.succeeds();
}

#[tokio::test]
async fn r_771_account_remove_sends_nothing_and_says_where() {
    let hub = hub().await;
    let run = hub.operator(TOKEN).run("code account remove Work").await;
    assert_ne!(run.code, 0, "{run:?}");
    run.says("Only the person in the Anima app or a browser");
    assert_eq!(hub.operations(), Vec::<String>::new());
}

#[tokio::test]
async fn thr_342_bot_change_names_an_account_and_keeps_it_until_it_cannot_apply() {
    let hub = hub().await;
    listed(&hub);
    let mut named = bot("ACTIVE", 3);
    named["account"] = json!(HOME);
    hub.answer("BotGet", data(json!({ "bot": named })));
    hub.answer("BotChange", data(json!({ "changeBot": bot("WAITING", 4) })));
    let operator = hub.operator(TOKEN);
    for (flags, account) in [
        ("--workers 3", json!(HOME)),
        ("--account Work", json!(WORK)),
        ("--default-account", Value::Null),
        ("--program codex", Value::Null),
        ("--device d-1 --folder /srv/app", Value::Null),
        ("--on-hub", json!(HOME)),
    ] {
        operator
            .run(&format!("code bot change nightly {flags}"))
            .await
            .succeeds();
        assert_eq!(
            last(&hub, "BotChange")["input"].get("account"),
            Some(&account),
            "{flags}"
        );
    }
}

#[tokio::test]
async fn thr_348_copy_sign_in_goes_to_the_named_account_or_a_new_one() {
    let hub = hub().await;
    let node = "0190a000-0000-7000-b000-0000000000aa";
    hub.answer(
        "AgentSignInCopy",
        data(
            json!({ "copyAgentSignInToHub": { "program": "claude_code", "deviceId": node,
            "copiedAt": "2026-12-31T10:00:00Z" } }),
        ),
    );
    let copy = format!("code bot copy-sign-in --program claude-code --from {node} --yes");
    let operator = hub.operator(TOKEN);
    operator
        .run(&format!("{copy} --account Work"))
        .await
        .succeeds();
    assert_eq!(
        last(&hub, "AgentSignInCopy"),
        json!({ "program": "claude_code", "device": node, "account": WORK })
    );
    operator
        .run(&format!("{copy} --label Team"))
        .await
        .succeeds();
    assert_eq!(
        last(&hub, "AgentSignInCopy"),
        json!({ "program": "claude_code", "device": node, "label": "Team" })
    );
}

#[tokio::test]
async fn thr_344_add_key_reads_the_key_from_standard_input_and_never_prints_it() {
    const KEY: &str = "zq-fake-key";
    let hub = hub().await;
    let mut kept = account(WORK, "claude_code", "Work");
    kept["kind"] = json!("API_KEY");
    hub.answer(
        "AgentAccountAddKey",
        data(json!({ "addHubAgentAccountKey": kept })),
    );
    let operator = hub.operator(TOKEN);
    let line = "code account add-key claude_code --account Work";
    let asked = operator.run_with_input(line, KEY).await;
    assert_ne!(asked.code, 0, "{asked:?}");
    asked.says("--yes");
    assert_eq!(hub.sent("AgentAccountAddKey"), Value::Null);

    let added = operator
        .run_with_input(&format!("{line} --yes"), &format!("{KEY}\n"))
        .await;
    added.succeeds().prints(&["Work"]);
    assert!(!format!("{added:?}").contains(KEY), "{added:?}");
    assert_eq!(
        hub.sent("AgentAccountAddKey"),
        json!({ "program": "claude_code", "key": KEY, "label": null, "account": WORK })
    );

    let none = operator
        .run_with_input("code account add-key codex --yes", "\n")
        .await;
    assert_ne!(none.code, 0, "{none:?}");
    none.says("held no key");
    for line in [format!("codex {KEY}"), KEY.to_owned()] {
        let argument = operator
            .run(&format!("code account add-key {line} --yes"))
            .await;
        assert_ne!(argument.code, 0, "the command takes no key as an argument");
        argument.says("takes no key as an argument");
        assert!(!format!("{argument:?}").contains(KEY), "{argument:?}");
    }
}
