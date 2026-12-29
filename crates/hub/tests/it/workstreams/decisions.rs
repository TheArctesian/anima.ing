//! Decisions, and the notes that a change of a decision or of the brief leaves (WKS-022 to
//! WKS-024, WKS-032).

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Streams, code, input, refused_fields};

async fn notes(streams: &Streams, id: &Value) -> Vec<Value> {
    let pieces = streams.get(id).await["pieces"].clone();
    let pieces = pieces.as_array().unwrap().iter();
    pieces.map(|piece| piece["notes"].clone()).collect()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_023_an_answer_is_used_one_time(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    let question = streams.question(&id, &piece).await;
    let other = streams.answer(question, 1, "Something else").await;
    assert_eq!(refused_fields(&other), ["answer"]);
    let answered = streams.answer(question, 1, "Keep them").await;
    let decision = &answered["data"]["decideWorkstreamQuestion"];
    assert_eq!(decision["answer"], "Keep them", "{answered}");
    assert_eq!(decision["reason"], "The tax office asks for them.");
    assert_eq!(decision["revision"], 2);
    assert_eq!(decision["byLead"], false);
    assert_eq!(decision["pieceIds"], json!([piece]));
    let again = streams.answer(question, 1, "New ones").await;
    assert_eq!(code(&again), "CONFLICT");
    assert_eq!(
        streams.get(&id).await["decisions"][0]["answer"],
        "Keep them"
    );
    assert_eq!(notes(&streams, &id).await, [json!([])], "a first answer");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_024_a_changed_decision_marks_the_unfinished_pieces_that_used_it(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let used = streams.piece(&id, "Uses it").await;
    let done = streams.piece(&id, "Done").await;
    streams.piece(&id, "Does not").await;
    let question = streams.question(&id, &used).await;
    sqlx::query("INSERT INTO workstreams.decision_pieces VALUES ($1, $2::uuid)")
        .bind(question)
        .bind(done.as_str())
        .execute(&pool)
        .await
        .unwrap();
    // The lead decided it: the person changes it all the same (WKS-039).
    sqlx::query(
        "UPDATE workstreams.decisions SET answer = 'Keep them', by_lead = true, decided_at = now()",
    )
    .execute(&pool)
    .await
    .unwrap();
    streams.decide(&done, "DONE").await;

    streams.answer(question, 1, "Keep them").await;
    assert_eq!(notes(&streams, &id).await[0], json!([]), "the same answer");
    let changed = streams.answer(question, 2, "New ones").await;
    let decision = &changed["data"]["decideWorkstreamQuestion"];
    assert_eq!(decision["byLead"], false, "{changed}");
    let expected = [json!(["DECISION_CHANGED"]), json!([]), json!([])];
    assert_eq!(notes(&streams, &id).await, expected);
    // Taking the finished piece again shows no note of before.
    streams.decide(&done, "ACCEPT").await;
    assert_eq!(notes(&streams, &id).await, expected);
    // The person accepts the piece as things are now; the word on one piece is of that piece.
    let mut other = input("Billing");
    other["brief"]["finishedWhen"] = json!("The office agrees.");
    let thread = streams.thread("working").await;
    streams.link(&used, json!({ "threadId": thread })).await;
    streams.link(&done, json!({ "threadId": thread })).await;
    streams.change(&id, 1, other).await;
    let both = json!(["DECISION_CHANGED", "BRIEF_CHANGED"]);
    let brief = json!(["BRIEF_CHANGED"]);
    assert_eq!(notes(&streams, &id).await, [both, brief.clone(), json!([])]);
    streams.decide(&used, "ACCEPT").await;
    assert_eq!(notes(&streams, &id).await, [json!([]), brief, json!([])]);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_032_a_changed_brief_marks_the_pieces_that_started_and_are_not_finished(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let started = streams.piece(&id, "Started").await;
    let done = streams.piece(&id, "Done").await;
    streams.piece(&id, "Waits").await;
    for piece in [&started, &done] {
        let thread = streams.thread("working").await;
        streams.link(piece, json!({ "threadId": thread })).await;
    }
    streams.decide(&done, "DONE").await;

    streams.change(&id, 1, input("Renamed")).await;
    let none = [json!([]), json!([]), json!([])];
    assert_eq!(notes(&streams, &id).await, none, "the same brief");
    let mut other = input("Renamed");
    other["brief"]["finishedWhen"] = json!("The office agrees.");
    streams.change(&id, 2, other).await;
    let expected = [json!(["BRIEF_CHANGED"]), json!([]), json!([])];
    assert_eq!(notes(&streams, &id).await, expected);
}
