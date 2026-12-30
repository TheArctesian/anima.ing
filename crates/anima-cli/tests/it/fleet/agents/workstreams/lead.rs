//! What the text output of `anima code stream` says of the work of the lead (WKS-010, WKS-033).

use serde_json::{Value, json};

use super::{PIECE, TOKEN, piece, stream};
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
