//! LOG-007 and RED-001 for the calls of a lead: a secret is refused, and no answer, entry, event or
//! log line holds a text of a call.

use std::fmt::Write as _;

use anima_hub::fleet::events::process_log;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{ASK, Desk, Lead, MOVE, PROPOSE, PROPOSE_DROP, SUMMARISE};
use crate::logs::Capture;

const MARKER: &str = "zq-agent-text-4411";
const SECRET: &str = "password=hunter2-hunter2";

/// Each call that takes a text, with `text` in each of them.
fn calls(piece: &Value, text: &str) -> [(&'static str, Value); 4] {
    [
        (
            PROPOSE,
            json!({ "key": format!("{MARKER}-1"), "title": text, "serves": text,
            "description": text, "finishLine": text }),
        ),
        (
            ASK,
            json!({ "key": format!("{MARKER}-2"), "question": text,
            "options": [text, "No"], "recommendation": text }),
        ),
        (PROPOSE_DROP, json!({ "piece": piece, "reason": text })),
        (SUMMARISE, json!({ "text": text })),
    ]
}

/// The words of each call that the hub refuses, with the marker or a secret in its values.
async fn refusals(desk: &Desk, lead: &Lead, piece: &Value) -> Vec<String> {
    let mut said = Vec::new();
    for (tool, arguments) in calls(piece, &format!("{MARKER} {SECRET}")) {
        said.push(desk.refused(lead, tool, arguments).await);
    }
    let mut key = calls(piece, "x")[0].1.clone();
    key["key"] = json!(SECRET);
    let mut repository = calls(piece, "x")[0].1.clone();
    repository["repositoryId"] = json!(MARKER);
    for (tool, arguments) in [
        (PROPOSE, key),
        (PROPOSE, repository),
        (MARKER, json!({ MARKER: MARKER })),
        (MOVE, json!({ "piece": MARKER })),
        (SUMMARISE, json!({ "text": "x", MARKER: MARKER })),
    ] {
        said.push(desk.refused(lead, tool, arguments).await);
    }
    said
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn log_007_no_answer_entry_event_or_log_line_holds_a_text_of_a_call(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    let desk = Desk::new(&pool).await;
    let lead = desk.lead().await;
    let piece = desk.streams.piece(&lead.workstream, "First").await;
    let before = desk.get(&lead).await;
    for words in refusals(&desk, &lead, &piece).await {
        assert!(!words.contains(MARKER), "an answer: {words}");
        assert!(!words.contains("hunter2"), "an answer: {words}");
    }
    assert_eq!(desk.get(&lead).await, before, "a refused call wrote");
    for (tool, arguments) in calls(&piece, MARKER) {
        let words = desk.done(&lead, tool, arguments).await;
        assert!(!words.contains(MARKER), "an answer: {words}");
    }
    assert!(desk.read(&lead).await.to_string().contains(MARKER));

    let mut written = capture.text();
    assert_ne!(written, "");
    let stored: Vec<String> = sqlx::query_scalar(
        "SELECT message FROM events.event_log \
         UNION ALL SELECT row_to_json(entry)::text FROM events.audit_log AS entry",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(
        stored
            .iter()
            .any(|row| row.contains("workstream.summary.write"))
    );
    for row in stored {
        writeln!(written, "{row}").unwrap();
    }
    for word in [MARKER, "hunter2"] {
        let line = written.lines().find(|line| line.contains(word));
        assert_eq!(line, None);
    }
}
