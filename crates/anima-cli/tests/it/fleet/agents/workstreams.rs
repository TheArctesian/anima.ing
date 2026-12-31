//! WKS-001 to WKS-010, WKS-020, WKS-023, CMD-030: `anima code stream` against the scripted hub.

use serde_json::{Value, json};

use crate::kit::fake_hub::{FakeHub, data, refusal};

mod lead;

const TOKEN: &str = "login-token-for-stream-tests";
const STREAM: &str = "0190a000-0000-7000-c000-000000000001";
const PROJECT: &str = "0190a000-0000-7000-c000-000000000002";
const REPOSITORY: &str = "0190a000-0000-7000-c000-000000000003";
const PIECE: &str = "0190a000-0000-7000-c000-000000000004";
const QUESTION: &str = "0190a000-0000-7000-c000-000000000005";

fn piece(state: &str, wait: &Value) -> Value {
    json!({
        "id": PIECE, "title": "Move the invoices", "description": "", "finishLine": "",
        "state": state, "wait": wait, "notes": ["BRIEF_CHANGED"], "serves": null, "waitsFor": [],
        "repositoryId": REPOSITORY, "threadIds": [], "pullRequestNumber": 7, "issueNumber": null,
        "mergedSha": null, "createdByLead": false,
        "dropProposed": "The shop has them.", "changedAt": "2026-12-28T10:00:00Z",
    })
}

fn stream(level: &str) -> Value {
    json!({
        "id": STREAM, "revision": 3, "name": "Billing", "state": "ACTIVE", "level": level,
        "brief": { "purpose": "Move the invoices.", "notPartOfIt": "The shop.",
                   "finishedWhen": "", "openQuestions": "" },
        "projectIds": [PROJECT], "leadBotId": null,
        "merges": [{ "repositoryId": REPOSITORY, "branch": "dev", "method": "SQUASH",
                     "ownProcedure": false, "broken": false }],
        "atOnce": 3, "review": true, "mergesOwnChecks": false, "readsEveryone": false,
        "pieces": [piece("WAITS_FOR_YOU", &json!("MERGE"))],
        "decisions": [{ "id": QUESTION, "revision": 5, "question": "Which numbers?",
            "options": ["Keep them", "New ones"], "recommendation": null, "answer": null,
            "reason": null, "byLead": false, "pieceIds": [PIECE],
            "askedAt": "2026-12-28T10:00:00Z", "decidedAt": null }],
        "summary": "The first piece is ready.", "summaryAt": "2026-12-28T10:00:00Z",
        "createdAt": "2026-12-28T10:00:00Z", "changedAt": "2026-12-28T10:00:00Z",
    })
}

/// The variables of the last request of `operation`.
fn last(hub: &FakeHub, operation: &str) -> Value {
    let seen = hub.seen().into_iter().rev();
    let mut sent = seen.filter(|request| request.operation == operation);
    sent.next().map_or(Value::Null, |request| request.variables)
}

/// A hub with the workstream Billing at the level WORK, and the names of its project.
async fn hub() -> FakeHub {
    let hub = FakeHub::start().await;
    hub.answer(
        "WorkstreamList",
        data(json!({ "workstreams": [stream("WORK")] })),
    );
    hub.answer(
        "WorkstreamGet",
        data(json!({ "workstream": stream("WORK") })),
    );
    hub.answer(
        "WorkstreamScope",
        data(
            json!({ "project": { "id": PROJECT, "name": "Shop", "repositories":
            [{ "id": REPOSITORY, "fullName": "acme/shop" }] } }),
        ),
    );
    hub
}

#[tokio::test]
async fn cmd_030_list_and_get_show_what_waits_for_the_person() {
    let hub = hub().await;
    let operator = hub.operator(TOKEN);
    let list = operator.run("code stream list").await;
    list.succeeds().prints(&["Billing", "WORK"]);
    let shown = operator.run("code stream get Billing").await;
    shown.succeeds().prints(&[
        "Move the invoices.",
        "WAITS_FOR_YOU (MERGE)",
        "Which numbers?",
        QUESTION,
        "The first piece is ready.",
        "The shop has them.",
    ]);
    assert_eq!(hub.sent("WorkstreamGet")["id"], STREAM);
    let json = operator.run("code stream list --json").await;
    assert_eq!(json.succeeds().json()[0]["pieces"][0]["wait"], "MERGE");
    operator.run("code stream get Nobody").await.exits(3);
}

#[tokio::test]
async fn cmd_030_a_name_that_two_workstreams_have_finds_none() {
    let hub = FakeHub::start().await;
    let mut other = stream("WORK");
    other["id"] = json!("0190a000-0000-7000-c000-0000000000ff");
    let both = json!({ "workstreams": [stream("WORK"), other] });
    hub.answer("WorkstreamList", data(both));
    let operator = hub.operator(TOKEN);
    let refused = operator.run("code stream pause Billing").await;
    refused.exits(3).says("give the ID");
    assert_eq!(hub.sent("WorkstreamSetState"), Value::Null);
}

#[tokio::test]
async fn wks_020_full_auto_shows_the_projects_and_branches_and_asks() {
    let hub = hub().await;
    let made = data(json!({ "makeWorkstream": stream("FULL_AUTO") }));
    hub.answer("WorkstreamMake", made);
    let operator = hub.operator(TOKEN);
    let line = format!(
        "code stream make --name Billing --purpose 'Move the invoices.' --projects {PROJECT} \
         --merge {REPOSITORY}:dev:squash"
    );
    let asked = operator.run(&line).await;
    asked.exits(2).says("acme/shop dev (SQUASH)").says("Shop");
    assert_eq!(hub.sent("WorkstreamMake"), Value::Null);

    let made = operator.run(&format!("{line} --yes")).await;
    made.succeeds().says("acme/shop dev (SQUASH)");
    let input = &hub.sent("WorkstreamMake")["input"];
    assert_eq!(input["level"], "FULL_AUTO");
    assert_eq!(input["confirmed"], true);
    assert_eq!(input["review"], true);
    let merge = json!([{ "repositoryId": REPOSITORY, "branch": "dev", "method": "SQUASH",
        "ownProcedure": false }]);
    assert_eq!(input["merges"], merge);
}

#[tokio::test]
async fn wks_020_full_auto_shows_each_wide_setting_before_it_asks() {
    let hub = hub().await;
    let line = format!(
        "code stream make --name Billing --projects {PROJECT} --merge {REPOSITORY}:dev:squash"
    );
    let operator = hub.operator(TOKEN);
    let wide = [
        "Merges own checks: on",
        "Reads everyone: on",
        "Review: off",
        "own procedure",
    ];
    let usual = operator.run(&line).await;
    usual.exits(2);
    for words in wide {
        assert!(!usual.stderr.contains(words), "{words}: {usual:?}");
    }
    let flags = "--merges-own-checks true --reads-everyone true --review false";
    let asked = operator.run(&format!("{line}:own {flags}")).await;
    asked.exits(2);
    for words in wide {
        asked.says(words);
    }
    let changed = format!("code stream change Billing --level full-auto {flags}");
    let asked = operator.run(&changed).await;
    asked.exits(2).says(wide[0]).says(wide[1]).says(wide[2]);
    assert_eq!(hub.sent("WorkstreamMake"), Value::Null);
    assert_eq!(hub.sent("WorkstreamChange"), Value::Null);
}

#[tokio::test]
async fn wks_018_a_lower_level_asks_nothing_and_confirms_nothing() {
    let hub = hub().await;
    let made = data(json!({ "makeWorkstream": stream("WORK") }));
    hub.answer("WorkstreamMake", made);
    let line = format!("code stream make --name Billing --level work --projects {PROJECT}");
    hub.operator(TOKEN).run(&line).await.succeeds();
    let input = &hub.sent("WorkstreamMake")["input"];
    assert_eq!(input["confirmed"], false);
    assert_eq!(input["merges"], json!([]));
    assert_eq!(hub.sent("WorkstreamScope"), Value::Null);
}

#[tokio::test]
async fn cmd_030_a_missing_flag_is_a_usage_error_before_the_hub() {
    let hub = FakeHub::start().await;
    for line in [
        "code stream make --name x --level work",
        "code stream make --projects p --level work",
        "code stream make --name x --projects p",
        "code stream make --name x --projects p --merge dev",
        "code stream change Billing",
        "code stream piece link p",
        "code stream piece link p --issue 1 --pull-request 2",
    ] {
        hub.operator(TOKEN).run(line).await.exits(2);
    }
    assert_eq!(hub.operations(), Vec::<String>::new());
}

#[tokio::test]
async fn wks_002_change_lays_the_flags_over_the_workstream_with_its_revision() {
    let hub = hub().await;
    let changed = data(json!({ "changeWorkstream": stream("WORK") }));
    hub.answer("WorkstreamChange", changed);
    let operator = hub.operator(TOKEN);
    let line = "code stream change Billing --finished-when 'All moved.' --review false";
    operator.run(line).await.succeeds();
    let sent = hub.sent("WorkstreamChange");
    assert_eq!(sent["revision"], 3);
    let input = &sent["input"];
    assert_eq!(input["brief"]["purpose"], "Move the invoices.");
    assert_eq!(input["brief"]["finishedWhen"], "All moved.");
    assert_eq!(input["review"], false);
    assert_eq!(input["atOnce"], 3);
    assert_eq!(input["merges"][0]["branch"], "dev");
    assert_eq!(input["confirmed"], false);
}

#[tokio::test]
async fn wks_020_a_raise_to_full_auto_asks_too() {
    let hub = hub().await;
    let changed = data(json!({ "changeWorkstream": stream("FULL_AUTO") }));
    hub.answer("WorkstreamChange", changed);
    let operator = hub.operator(TOKEN);
    let line = "code stream change Billing --level full-auto";
    operator.run(line).await.exits(2).says("acme/shop dev");
    assert_eq!(hub.sent("WorkstreamChange"), Value::Null);
    operator.run(&format!("{line} --yes")).await.succeeds();
    assert_eq!(hub.sent("WorkstreamChange")["input"]["confirmed"], true);
}

#[tokio::test]
async fn wks_001_pause_resume_finish_and_delete_send_the_revision_and_the_name() {
    let hub = hub().await;
    let answered = data(json!({ "setWorkstreamState": stream("WORK") }));
    hub.answer("WorkstreamSetState", answered);
    let operator = hub.operator(TOKEN);
    for (verb, state) in [
        ("pause", "PAUSED"),
        ("resume", "ACTIVE"),
        ("finish", "FINISHED"),
    ] {
        let run = operator.run(&format!("code stream {verb} Billing")).await;
        run.succeeds();
        let sent = json!({ "id": STREAM, "revision": 3, "state": state });
        assert_eq!(last(&hub, "WorkstreamSetState"), sent);
    }
    hub.answer(
        "WorkstreamDelete",
        refusal(
            "CONFLICT",
            "A thread of the workstream works: stop it first.",
        ),
    );
    let run = operator.run("code stream delete Billing --confirm Billing");
    assert_ne!(run.await.code, 0);
    let sent = json!({ "id": STREAM, "confirm": "Billing" });
    assert_eq!(hub.sent("WorkstreamDelete"), sent);
}

#[tokio::test]
async fn wks_005_the_piece_commands_send_their_mutations() {
    let hub = hub().await;
    let accepted = piece("ACCEPTED", &Value::Null);
    for (operation, root) in [
        ("WorkstreamPieceAdd", "addWorkstreamPiece"),
        ("WorkstreamPieceDecide", "decideWorkstreamPiece"),
        ("WorkstreamPieceLink", "linkWorkstreamPiece"),
    ] {
        hub.answer(operation, data(json!({ root: accepted })));
    }
    let ordered = data(json!({ "orderWorkstreamPieces": stream("WORK") }));
    hub.answer("WorkstreamPieceOrder", ordered);
    let operator = hub.operator(TOKEN);
    let request = "0190a000-0000-7000-c000-0000000000aa";
    let add = format!(
        "code stream piece add Billing --title Move --waits-for {PIECE} --request {request}"
    );
    operator.run(&add).await.succeeds();
    let sent = hub.sent("WorkstreamPieceAdd");
    assert_eq!(sent["workstream"], STREAM);
    assert_eq!(sent["request"], request);
    assert_eq!(sent["input"]["waitsFor"], json!([PIECE]));
    for (verb, decision) in [("accept", "ACCEPT"), ("drop", "DROP"), ("done", "DONE")] {
        let run = operator
            .run(&format!("code stream piece {verb} {PIECE}"))
            .await;
        run.succeeds();
        let sent = json!({ "id": PIECE, "decision": decision });
        assert_eq!(last(&hub, "WorkstreamPieceDecide"), sent);
    }
    let link = format!("code stream piece link {PIECE} --pull-request 7");
    operator.run(&link).await.succeeds();
    let link = &hub.sent("WorkstreamPieceLink")["link"];
    assert_eq!(*link, json!({ "pullRequestNumber": 7 }));
    let order = format!("code stream piece order Billing {PIECE}");
    operator.run(&order).await.succeeds();
    let sent = json!({ "workstream": STREAM, "revision": 3, "pieces": [PIECE] });
    assert_eq!(hub.sent("WorkstreamPieceOrder"), sent);
}

#[tokio::test]
async fn wks_023_decide_sends_the_revision_of_the_question() {
    let hub = hub().await;
    let mut decided = stream("WORK")["decisions"][0].clone();
    decided["answer"] = json!("Keep them");
    let decided = data(json!({ "decideWorkstreamQuestion": decided }));
    hub.answer("WorkstreamQuestionDecide", decided);
    let operator = hub.operator(TOKEN);
    let line = format!("code stream decide {QUESTION} --answer 'Keep them'");
    operator.run(&line).await.succeeds().prints(&["Keep them"]);
    let sent = hub.sent("WorkstreamQuestionDecide");
    assert_eq!(sent["revision"], 5);
    assert_eq!(sent["answer"], "Keep them");
    let unknown = operator.run("code stream decide nope --answer x").await;
    unknown.exits(3);
}
