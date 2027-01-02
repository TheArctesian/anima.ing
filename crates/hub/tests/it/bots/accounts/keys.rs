//! THR-344, task TH257: an API key as an account of the hub. Who gives one, what it replaces, the form
//! in which a run gets it, and that no answer, log line, event, audit entry or column holds it.

use std::fmt::Write as _;

use anima_hub::fleet::{
    bots::{model::Program, runner::start_sign_in},
    events::process_log,
};
use anima_runner_channel::message::from_hub::SignInForm;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{REMOVE, RENAME, actions, listed};
use crate::{
    bots::{Bots, add_account, code, test_vault},
    logs::Capture,
};

const ADD: &str = "mutation($program: String!, $key: String!, $label: String, $account: ID) { \
    addHubAgentAccountKey(program: $program, key: $key, label: $label, account: $account) { \
    id program label kind deviceId isDefault state } }";
const MARKER: &str = "zq-fake-key-4417";

async fn added(bots: &Bots, variables: Value) -> Value {
    let answer = bots.post(ADD, variables).await;
    let account = answer["data"]["addHubAgentAccountKey"].clone();
    assert!(account.is_object(), "{answer}");
    account
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_344_the_first_key_of_a_program_is_its_default_and_a_run_gets_it_as_a_key(
    pool: PgPool,
) {
    let bots = Bots::new(&pool).await;
    let first = added(&bots, json!({ "program": "claude_code", "key": MARKER })).await;
    assert_eq!(first["kind"], "API_KEY");
    assert_eq!(first["isDefault"], true);
    assert_eq!(first["state"], "NOT_USED");
    assert_eq!(first["deviceId"], Value::Null);
    let held = start_sign_in(&pool, &test_vault(), (Program::ClaudeCode, None))
        .await
        .unwrap();
    assert_eq!(held.form, SignInForm::ApiKey);
    assert_eq!(held.bytes.expose(), MARKER.as_bytes());
    let file = start_sign_in(&pool, &test_vault(), (Program::Codex, None))
        .await
        .unwrap();
    assert_eq!(file.form, SignInForm::LoginFile);

    let second = json!({ "program": "claude_code", "key": "zq-other", "label": "Team" });
    let second = added(&bots, second).await;
    assert_eq!(
        (&second["label"], &second["isDefault"]),
        (&json!("Team"), &json!(false))
    );

    let new = json!({ "program": "claude_code", "key": "zq-new", "account": first["id"] });
    assert_eq!(added(&bots, new).await["id"], first["id"]);
    let held = start_sign_in(&pool, &test_vault(), (Program::ClaudeCode, None))
        .await
        .unwrap();
    assert_eq!(held.bytes.expose(), b"zq-new");
    assert_eq!(
        actions(&pool).await,
        [
            "agent.account.add",
            "agent.account.add",
            "agent.account.sign_in"
        ]
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_344_a_key_replaces_no_sign_in_and_a_bad_one_is_refused(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let sign_in = add_account(&pool, "Work", b"{}").await;
    let key = |key: &str| json!({ "program": "codex", "key": key });
    let mut on_sign_in = key(MARKER);
    on_sign_in["account"] = json!(sign_in);
    let mut taken = key(MARKER);
    taken["label"] = json!("Work");
    let mut both = on_sign_in.clone();
    both["label"] = json!("Other");
    let unknown = json!({ "program": "goose", "key": MARKER });
    let long = "k".repeat(4097);
    let bad = [
        on_sign_in,
        taken,
        both,
        unknown,
        key(""),
        key("two\nlines"),
        key("k\u{e9}y"),
        key(&long),
    ];
    for variables in bad {
        let refused = bots.post(ADD, variables).await;
        assert_eq!(code(&refused), "VALIDATION", "{refused}");
        assert!(!refused.to_string().contains(MARKER), "{refused}");
    }
    assert_eq!(listed(&bots).await.len(), 2);
    assert_eq!(actions(&pool).await, Vec::<String>::new());
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_344_a_key_takes_no_bots_over_from_a_default_that_is_gone(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    add_account(&pool, "Work", b"{}").await;
    let first = listed(&bots).await[0]["id"].clone();
    let removed = bots.post(REMOVE, json!({ "id": first })).await;
    assert_eq!(removed["data"]["removeHubAgentAccount"], true, "{removed}");
    let key = added(&bots, json!({ "program": "codex", "key": MARKER })).await;
    assert_eq!(key["isDefault"], false, "{key}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_344_only_a_person_gives_a_key(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let variables = json!({ "program": "codex", "key": MARKER, "label": "Key" });
    let key = bots.key("WRITE").await;
    let by_key = bots.hub.post(Some(&key), ADD, variables.clone()).await;
    let by_agent = bots.as_agent(ADD, variables.clone()).await;
    for refused in [by_key, by_agent] {
        assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    }
    let command_line = bots.command_line().await;
    let kept = bots.hub.post(Some(&command_line), ADD, variables).await;
    assert_eq!(
        kept["data"]["addHubAgentAccountKey"]["label"], "Key",
        "{kept}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_344_no_answer_log_line_event_entry_or_column_holds_a_key(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    let bots = Bots::new(&pool).await;
    let mut signals = bots.hub.bus.subscribe();
    let kept = added(&bots, json!({ "program": "claude_code", "key": MARKER })).await;
    let written_in_the_query = format!(
        "mutation {{ addHubAgentAccountKey(program: \"claude_code\", key: \"{MARKER}\") {{ nothing }} }}"
    );
    let broken = bots.post(&written_in_the_query, json!({})).await;
    assert!(broken["errors"].is_array(), "{broken}");
    let renamed = json!({ "id": kept["id"], "label": "Team" });
    let answers = [kept, broken, bots.post(RENAME, renamed).await];

    let mut written = capture.text();
    assert!(!written.is_empty(), "the log is read");
    while let Ok(signal) = signals.try_recv() {
        writeln!(written, "{signal:?}").unwrap();
    }
    for answer in &answers {
        writeln!(written, "{answer}").unwrap();
    }
    let stored: Vec<String> = sqlx::query_scalar(
        "SELECT message FROM events.event_log UNION ALL \
         SELECT action || ' ' || change::text FROM events.audit_log UNION ALL \
         SELECT row_to_json(a)::text FROM bots.agent_accounts a UNION ALL \
         SELECT encode(convert_to(row_to_json(v)::text, 'UTF8'), 'escape') \
         FROM bots.agent_account_values v",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert!(stored.iter().any(|row| row.contains("agent.account.add")));
    written.push_str(&stored.join("\n"));
    let mut as_bytes = String::new();
    for byte in MARKER.bytes() {
        write!(as_bytes, "{byte:02x}").unwrap();
    }
    assert!(!written.contains(MARKER) && !written.contains(&as_bytes));
}
