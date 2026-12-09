//! THR-280 and LOG-007: the instructions of a bot are in its record and in `Bot.instructions`
//! only. No audit entry, event, log line or error holds them.

use std::fmt::Write as _;

use anima_hub::fleet::events::process_log;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Bots, DELETE, askers_query, change_query, confirm_query, input, make_query};
use crate::logs::Capture;

const MARKER: &str = "zq-instructions-7731";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th189_no_audit_entry_event_log_line_or_error_holds_the_instructions(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    let bots = Bots::new(&pool).await;
    let mut signals = bots.hub.bus.subscribe();
    let first = format!("{MARKER} first: open the pull request.");
    let second = format!("{MARKER} second: close it.");

    let made = bots.make("quiet", &first).await;
    let id = made["id"].clone();
    let mut answers = vec![
        bots.post(
            &change_query(),
            json!({ "id": id, "revision": 1, "input": input("quiet", &second) }),
        )
        .await,
        bots.post(&confirm_query(), json!({ "id": id, "revision": 2 }))
            .await,
        bots.post(
            &askers_query(),
            json!({ "id": id, "revision": 3, "accounts": ["42"] }),
        )
        .await,
        bots.post(
            "mutation($id: ID!) { pauseBot(id: $id) { id } }",
            json!({ "id": id }),
        )
        .await,
        bots.post(
            "mutation($id: ID!) { resumeBot(id: $id) { id } }",
            json!({ "id": id }),
        )
        .await,
        bots.post(
            "mutation($id: ID!) { stopBot(id: $id) { id } }",
            json!({ "id": id }),
        )
        .await,
    ];
    let refused_text = format!("{MARKER}\u{7}{}", "x".repeat(20_001));
    let refusals = [
        json!({ "input": input("quiet", &first) }),
        json!({ "input": input("BAD NAME", &refused_text) }),
        json!({ "input": { "name": "x", "program": "codex", "projectId": MARKER,
            "repositoryId": MARKER, "instructions": first, "workers": -1 } }),
    ];
    for variables in refusals {
        let refused = bots.post(&make_query(), variables).await;
        assert!(refused["errors"].is_array(), "{refused}");
        answers.push(refused);
    }
    let stale = json!({ "id": id, "revision": 1, "input": input("quiet", &first) });
    answers.push(bots.post(&change_query(), stale).await);
    answers.push(
        bots.post(DELETE, json!({ "id": id, "confirm": MARKER }))
            .await,
    );
    answers.push(
        bots.post(DELETE, json!({ "id": id, "confirm": "quiet" }))
            .await,
    );

    for answer in &answers {
        let errors = answer["errors"].to_string();
        assert!(
            !errors.contains(MARKER),
            "an error holds the instructions: {errors}"
        );
    }
    let mut written = capture.text();
    while let Ok(signal) = signals.try_recv() {
        writeln!(written, "{signal:?}").unwrap();
    }
    assert!(
        !written.contains(MARKER),
        "a log line or an event holds the instructions"
    );
    let stored: Vec<String> = sqlx::query_scalar(
        "SELECT message FROM events.event_log UNION ALL \
         SELECT action || ' ' || change::text FROM events.audit_log",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let actions: Vec<&String> = stored.iter().filter(|row| row.contains("bot.")).collect();
    assert!(
        actions.len() >= 7,
        "each change wrote its entry: {stored:?}"
    );
    for row in &stored {
        assert!(
            !row.contains(MARKER),
            "a stored entry holds the instructions: {row}"
        );
    }
    let change: Value = sqlx::query_scalar(
        "SELECT change FROM events.audit_log WHERE change->>'action' = 'bot.change'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(change["changed"], json!(["instructions"]), "{change}");
}
