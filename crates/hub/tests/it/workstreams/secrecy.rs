//! LOG-007: the text of the person is in the record only. No audit entry, event, log line or error
//! holds a name, a title, a brief, a question, an answer or a reason.

use std::fmt::Write as _;

use anima_hub::fleet::events::process_log;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{DELETE, REPOSITORY, Streams, full_auto, input};
use crate::logs::Capture;

const MARKER: &str = "zq-person-text-4410";

/// A workstream whose each text holds the marker.
fn marked(purpose: &str) -> Value {
    let mut input = full_auto(&format!("{MARKER} name"));
    input["brief"] = json!({
        "purpose": format!("{MARKER} {purpose}"), "notPartOfIt": MARKER,
        "finishedWhen": MARKER, "openQuestions": MARKER,
    });
    input
}

/// Changes that the hub refuses, each with the marker in its input.
async fn refusals(streams: &Streams, id: &Value, question: Uuid) -> Vec<Value> {
    let mut wrong = input(&format!("{MARKER}\n"));
    wrong["brief"]["purpose"] = json!(format!("{MARKER} password=hunter2-hunter2"));
    wrong["projectIds"] = json!([MARKER]);
    wrong["merges"] = json!([{ "repositoryId": MARKER, "branch": format!("{MARKER} x"),
        "method": "MERGE" }]);
    vec![
        streams.make(wrong).await,
        streams.change(id, 1, marked("late")).await,
        streams.answer(question, 2, &format!("{MARKER} no")).await,
        streams
            .post(DELETE, json!({ "id": id, "confirm": MARKER }))
            .await,
    ]
}

/// A workstream, its piece and a question of it, whose each text holds the marker.
async fn record(streams: &Streams) -> (Value, Value, Uuid) {
    let id = streams.made(marked("first")).await["id"].clone();
    let outline = json!({ "title": MARKER, "description": MARKER, "finishLine": MARKER,
        "repositoryId": REPOSITORY });
    let added = streams.add(&id, Uuid::now_v7(), outline).await;
    let piece = added["data"]["addWorkstreamPiece"]["id"].clone();
    let question = streams.question(&id, &piece).await;
    sqlx::query("UPDATE workstreams.decisions SET question = $1, options = ARRAY[$1, 'No']")
        .bind(MARKER)
        .execute(&streams.pool)
        .await
        .unwrap();
    (id, piece, question)
}

/// Does each change one time, and gives the answers with an error.
async fn run_each_change(streams: &Streams) -> Vec<Value> {
    let (id, piece, question) = record(streams).await;
    let thread = streams.thread("idle").await;
    let state = "mutation($id: ID!) { \
        setWorkstreamState(id: $id, revision: 2, state: PAUSED) { id } }";
    let order = "mutation($id: ID!, $pieces: [ID!]!) { \
        orderWorkstreamPieces(workstream: $id, revision: 3, pieces: $pieces) { id } }";
    for changed in [
        streams.change(&id, 1, marked("second")).await,
        streams.post(state, json!({ "id": id })).await,
        streams
            .post(order, json!({ "id": id, "pieces": [piece] }))
            .await,
        streams.link(&piece, json!({ "threadId": thread })).await,
        streams.decide(&piece, "DROP").await,
        streams.answer(question, 1, MARKER).await,
    ] {
        assert!(changed["errors"].is_null(), "{changed}");
    }
    let refused = refusals(streams, &id, question).await;
    let name = format!("{MARKER} name");
    let deleted = streams.post(DELETE, json!({ "id": id, "confirm": name }));
    assert!(deleted.await["errors"].is_null());
    refused
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn log_007_no_entry_event_log_line_or_error_holds_the_text_of_the_person(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    let streams = Streams::new(&pool).await;
    let mut signals = streams.bots.hub.bus.subscribe();
    for refused in run_each_change(&streams).await {
        let errors = refused["errors"].to_string();
        assert!(errors.contains("code"), "no error: {refused}");
        assert!(!errors.contains(MARKER), "an error: {errors}");
    }
    let mut written = capture.text();
    while let Ok(signal) = signals.try_recv() {
        writeln!(written, "{signal:?}").unwrap();
    }
    assert!(!written.contains(MARKER), "a log line or an event");
    assert_eq!(
        streams.actions().await,
        [
            "workstream.make",
            "workstream.piece.add",
            "workstream.change",
            "workstream.state",
            "workstream.piece.order",
            "workstream.piece.link",
            "workstream.piece.decide",
            "workstream.question.decide",
            "workstream.delete",
        ]
    );
    let stored: Vec<String> = sqlx::query_scalar(
        "SELECT message FROM events.event_log UNION ALL SELECT change::text FROM events.audit_log",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    for row in &stored {
        assert!(!row.contains(MARKER), "a stored entry: {row}");
    }
    let change: Value = sqlx::query_scalar(
        "SELECT change FROM events.audit_log WHERE change->>'action' = 'workstream.change'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(change["changed"], json!(["brief.purpose"]), "{change}");
    assert_eq!(change["level"], "full_auto");
    assert_eq!(change["merges"][0]["branch"], "dev");
}
