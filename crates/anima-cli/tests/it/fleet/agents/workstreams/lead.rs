//! What the text output of `anima code stream` says of the work of the lead (WKS-010, WKS-033).

use serde_json::{Value, json};

use super::{PIECE, STREAM, TOKEN, piece, stream};
use crate::kit::fake_hub::{FakeHub, data};

/// WKS-010, WKS-033: the person sees what an agent wrote, and that an agent wrote it, before the
/// word on it. The text of the lead reaches the terminal with no control character.
#[tokio::test]
async fn wks_010_the_text_output_says_what_is_of_the_lead() {
    let hub = FakeHub::start().await;
    let mut proposed = piece("PROPOSED", &Value::Null);
    proposed["createdByLead"] = json!(true);
    proposed["description"] = json!("Copy each\u{1b}[2J row.");
    proposed["finishLine"] = json!("The totals agree.");
    proposed["serves"] = json!("The purpose\u{1b}]0;x\u{7} names them.");
    let mut asking = stream("WORK");
    asking["pieces"] = json!([proposed]);
    asking["decisions"][0]["recommendation"] = json!("Keep\u{1b}[31m them.");
    hub.answer(
        "WorkstreamList",
        data(json!({ "workstreams": [stream("WORK")] })),
    );
    hub.answer("WorkstreamGet", data(json!({ "workstream": asking })));
    let decided = data(json!({ "decideWorkstreamPiece": proposed }));
    hub.answer("WorkstreamPieceDecide", decided);
    let operator = hub.operator(TOKEN);
    let shown = operator.run("code stream get Billing").await;
    shown.succeeds().prints(&[
        "PROPOSED (by the lead)",
        "row.",
        "The totals agree.",
        "The lead says it serves",
        "names them.",
        "The lead asks",
        "The lead recommends",
    ]);
    assert!(!shown.stdout.contains(['\u{1b}', '\u{7}']), "{shown:?}");
    let line = format!("code stream piece accept {PIECE}");
    let record = operator.run(&line).await;
    record.succeeds().prints(&[
        "the lead",
        "row.",
        "The totals agree.",
        "The lead says it serves",
        "names them.",
    ]);
    assert!(!record.stdout.contains(['\u{1b}', '\u{7}']), "{record:?}");
}

/// WKS-048: the message goes out as it is written, with the request of the caller for a repeat.
#[tokio::test]
async fn wks_048_tell_sends_the_text_to_the_lead_of_the_named_workstream() {
    const REQUEST: &str = "0190a000-0000-7000-c000-0000000000ab";
    let hub = super::hub().await;
    let told = data(json!({ "tellWorkstreamLead": stream("WORK") }));
    hub.answer("WorkstreamTell", told);
    let operator = hub.operator(TOKEN);
    let line = format!("code stream tell Billing 'Oldest first.' --request {REQUEST}");
    operator.run(&line).await.succeeds().prints(&["Billing"]);
    let sent = json!({ "workstream": STREAM, "request": REQUEST, "text": "Oldest first." });
    assert_eq!(hub.sent("WorkstreamTell"), sent);
}

/// WKS-057: the person sees what stops, what waits for its computer and what only that computer stops.
#[tokio::test]
async fn wks_057_stop_names_the_threads_that_stop_that_wait_and_that_it_cannot_stop() {
    let hub = super::hub().await;
    let mut paused = stream("WORK");
    paused["state"] = json!("PAUSED");
    let stopped = data(json!({ "stopWorkstream": { "workstream": paused,
        "stoppedThreadIds": ["t-sent"], "waitingThreadIds": ["t-off"],
        "notStoppedThreadIds": [] } }));
    hub.answer("WorkstreamStop", stopped);
    let shown = hub.operator(TOKEN).run("code stream stop Billing").await;
    shown
        .succeeds()
        .prints(&["PAUSED", "t-sent", "t-off", "none"]);
    assert_eq!(hub.sent("WorkstreamStop"), json!({ "id": STREAM }));
}
