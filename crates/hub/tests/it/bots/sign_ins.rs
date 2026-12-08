//! The copies of sign-ins that the hub keeps for its bots (THR-264, task TH204): who may read or
//! remove them, what the read shows, what a removal does, how the runner writes one, and the
//! value that never leaves the store (LOG-007, Section 6.15.1).

use std::{
    fmt::Write as _,
    os::unix::fs::{PermissionsExt as _, symlink},
    sync::Arc,
};

use anima_hub::{
    clock::{Clock, FixedClock},
    fleet::{
        bots::{
            Error,
            model::Program,
            runner::{home::write_sign_in, load::HubLoad},
            sign_ins::{self, Removal},
        },
        events::{Bus, process_log},
    },
};
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Bots, DEVICE, code, confirm_query, plant};
use crate::{
    hub::{Hub, dependencies, start, test_vault},
    logs::Capture,
};

const LIST: &str = "{ hubAgentSignIns { program deviceId copiedAt } }";
const REMOVE: &str = "mutation($program: AgentThreadLaunchProgram!) { \
    removeHubAgentSignIn(program: $program) }";
const STATE: &str = "query($id: ID!) { bot(id: $id) { state reason } }";
const MARKER: &str = "zq-sign-in-marker-5521";
/// A node that is not the source of the copy.
const OTHER_DEVICE: &str = "0190a000-0000-7000-8002-0000000000ff";

async fn copies(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM bots.hub_sign_ins")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "./migrations")]
async fn th204_only_a_person_with_the_login_token_reads_or_removes_a_copied_sign_in(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let codex = json!({ "program": "codex" });
    for scope in ["READ", "WRITE"] {
        let key = bots.key(scope).await;
        let read = bots.hub.post(Some(&key), LIST, json!({})).await;
        assert_eq!(code(&read), "FORBIDDEN", "{scope}: {read}");
        let removed = bots.hub.post(Some(&key), REMOVE, codex.clone()).await;
        assert_eq!(code(&removed), "FORBIDDEN", "{scope}: {removed}");
    }
    let read = bots.as_agent(LIST, json!({})).await;
    assert_eq!(code(&read), "FORBIDDEN", "{read}");
    let removed = bots.as_agent(REMOVE, codex.clone()).await;
    assert_eq!(code(&removed), "FORBIDDEN", "{removed}");
    let anonymous = bots.hub.post(None, LIST, json!({})).await;
    assert!(anonymous["errors"].is_array(), "{anonymous}");
    assert_eq!(copies(&pool).await, 1, "no refused call removed the copy");

    let read = bots.post(LIST, json!({})).await;
    let copy = &read["data"]["hubAgentSignIns"][0];
    assert_eq!(
        (&copy["program"], &copy["deviceId"]),
        (&json!("codex"), &json!(DEVICE)),
        "{read}"
    );
    let copied_at: DateTime<Utc> = copy["copiedAt"].as_str().unwrap().parse().unwrap();
    assert_eq!(copied_at, start());
}

#[sqlx::test(migrations = "./migrations")]
async fn th204_the_read_of_a_copy_has_no_field_that_could_hold_the_sign_in(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let query = "{ __type(name: \"HubAgentSignIn\") { fields { name } } }";
    let shape = bots.post(query, json!({})).await;
    let mut fields: Vec<&str> = shape["data"]["__type"]["fields"]
        .as_array()
        .unwrap_or_else(|| panic!("{shape}"))
        .iter()
        .filter_map(|field| field["name"].as_str())
        .collect();
    fields.sort_unstable();
    assert_eq!(fields, ["copiedAt", "deviceId", "program"]);
    let stored: Vec<u8> = sqlx::query_scalar("SELECT ciphertext FROM bots.hub_sign_ins")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert!(
        !stored.windows(7).any(|part| part == b"harness"),
        "the copy is sealed at rest"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn th204_a_removal_deletes_the_copy_and_breaks_each_bot_on_the_hub(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let id = bots.make("nightly", "Read the logs.").await["id"].clone();
    let confirmed = bots
        .post(&confirm_query(), json!({ "id": id, "revision": 1 }))
        .await;
    assert_eq!(
        confirmed["data"]["confirmBotTerms"]["state"], "ACTIVE",
        "{confirmed}"
    );

    let removed = bots.post(REMOVE, json!({ "program": "codex" })).await;
    assert_eq!(removed["data"]["removeHubAgentSignIn"], true, "{removed}");
    assert_eq!(copies(&pool).await, 0);
    let listed = bots.post(LIST, json!({})).await;
    assert_eq!(listed["data"]["hubAgentSignIns"], json!([]), "{listed}");
    let bot = bots.post(STATE, json!({ "id": id })).await;
    assert_eq!(
        bot["data"]["bot"],
        json!({ "state": "BROKEN", "reason": "HUB_SIGN_IN_MISSING" }),
        "{bot}"
    );
    let again = bots.post(REMOVE, json!({ "program": "codex" })).await;
    assert_eq!(again["data"]["removeHubAgentSignIn"], false, "{again}");

    let entries: Vec<Value> = sqlx::query_scalar(
        "SELECT change FROM events.audit_log WHERE change->>'action' = 'agent.sign_in.remove'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        entries,
        [
            json!({ "action": "agent.sign_in.remove", "program": "codex", "deviceId": DEVICE,
            "cause": "person" })
        ],
        "one entry, for the removal that deleted a copy"
    );

    plant(&pool, Program::Codex, DEVICE, b"{}").await;
    let bot = bots.post(STATE, json!({ "id": id })).await;
    assert_eq!(bot["data"]["bot"]["state"], "ACTIVE", "{bot}");
}

#[sqlx::test(migrations = "./migrations")]
async fn th204_a_sign_out_removes_only_a_copy_from_that_node(pool: PgPool) {
    plant(&pool, Program::Codex, DEVICE, b"{}").await;
    let mut conn = pool.acquire().await.unwrap();
    let other = OTHER_DEVICE.parse().unwrap();
    let source = DEVICE.parse().unwrap();

    let kept = sign_ins::remove(&mut conn, Program::Codex, (Removal::SignedOut, Some(other)))
        .await
        .unwrap();
    assert_eq!(kept, None, "a sign-out on a different node keeps the copy");
    let none = sign_ins::remove(
        &mut conn,
        Program::ClaudeCode,
        (Removal::SignedOut, Some(source)),
    )
    .await
    .unwrap();
    assert_eq!(none, None);
    let removed = sign_ins::remove(
        &mut conn,
        Program::Codex,
        (Removal::SignedOut, Some(source)),
    )
    .await
    .unwrap()
    .expect("the copy from the node that signed out");
    assert_eq!((removed.program, removed.device), (Program::Codex, source));
    assert_eq!(copies(&pool).await, 0);
}

#[sqlx::test(migrations = "./migrations")]
async fn th204_the_runner_writes_the_copy_for_the_hub_user_alone(pool: PgPool) {
    plant(&pool, Program::ClaudeCode, DEVICE, b"{\"claudeAiOauth\":1}").await;
    let home = tempfile::tempdir().unwrap();
    write_sign_in(&pool, &test_vault(), Program::ClaudeCode, home.path())
        .await
        .unwrap();
    let file = home.path().join(".claude/.credentials.json");
    assert_eq!(std::fs::read(&file).unwrap(), b"{\"claudeAiOauth\":1}");
    let mode =
        |path: &std::path::Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode(&file), 0o600);
    assert_eq!(mode(&home.path().join(".claude")), 0o700);

    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    write_sign_in(&pool, &test_vault(), Program::ClaudeCode, home.path())
        .await
        .unwrap();
    assert_eq!(mode(&file), 0o600, "a second write sets the mode again");

    let missing = write_sign_in(&pool, &test_vault(), Program::Codex, home.path()).await;
    assert!(matches!(missing, Err(Error::NoHubSignIn)), "{missing:?}");
}

#[sqlx::test(migrations = "./migrations")]
async fn th204_the_runner_never_follows_a_link_that_a_run_left_in_its_home(pool: PgPool) {
    plant(&pool, Program::Codex, DEVICE, b"{}").await;
    let home = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    symlink(elsewhere.path(), home.path().join(".codex")).unwrap();
    let folder = write_sign_in(&pool, &test_vault(), Program::Codex, home.path()).await;
    assert!(matches!(folder, Err(Error::RunnerFiles(_))), "{folder:?}");

    std::fs::remove_file(home.path().join(".codex")).unwrap();
    std::fs::create_dir(home.path().join(".codex")).unwrap();
    let target = elsewhere.path().join("taken");
    symlink(&target, home.path().join(".codex/auth.json")).unwrap();
    let file = write_sign_in(&pool, &test_vault(), Program::Codex, home.path()).await;
    assert!(matches!(file, Err(Error::RunnerFiles(_))), "{file:?}");
    assert!(
        !target.exists(),
        "the sign-in never reached the target of the link"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn th204_a_hub_bot_on_a_small_hub_needs_the_load_confirmed(pool: PgPool) {
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(start()));
    let mut parts = dependencies(&pool, clock, Bus::new(16));
    parts.hub_load = HubLoad { small: true };
    let bots = Bots::serving(&pool, Hub::serving(&pool, parts)).await;
    let made = bots.make("heavy", "Build it.").await;
    assert_eq!(made["hubLoadWarning"], true, "{made}");

    let refused = bots
        .post(&confirm_query(), json!({ "id": made["id"], "revision": 1 }))
        .await;
    assert_eq!(code(&refused), "VALIDATION", "{refused}");
    let query = "mutation($id: ID!) { confirmBotTerms(id: $id, revision: 1, hubLoad: true) \
        { state hubLoadWarning } }";
    let confirmed = bots.post(query, json!({ "id": made["id"] })).await;
    assert_eq!(
        confirmed["data"]["confirmBotTerms"],
        json!({ "state": "ACTIVE", "hubLoadWarning": true }),
        "{confirmed}"
    );
}

#[sqlx::test(migrations = "./migrations")]
async fn th204_no_log_event_error_audit_entry_or_answer_holds_the_sign_in(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    let bots = Bots::new(&pool).await;
    let mut signals = bots.hub.bus.subscribe();
    plant(&pool, Program::ClaudeCode, DEVICE, MARKER.as_bytes()).await;
    let claude = json!({ "program": "claude_code" });
    let key = bots.key("WRITE").await;

    let mut written = String::new();
    let answers = [
        bots.post(LIST, json!({})).await,
        bots.hub.post(Some(&key), LIST, json!({})).await,
        bots.hub.post(Some(&key), REMOVE, claude.clone()).await,
        bots.as_agent(REMOVE, claude.clone()).await,
        bots.post(
            "{ __type(name: \"HubAgentSignIn\") { fields { name description } } }",
            json!({}),
        )
        .await,
    ];
    let home = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    symlink(elsewhere.path(), home.path().join(".claude")).unwrap();
    let refused = write_sign_in(&pool, &test_vault(), Program::ClaudeCode, home.path())
        .await
        .unwrap_err();
    writeln!(written, "{refused} {refused:?}").unwrap();
    let removed = bots.post(REMOVE, claude).await;
    assert_eq!(removed["data"]["removeHubAgentSignIn"], true, "{removed}");

    for answer in answers.iter().chain([&removed]) {
        writeln!(written, "{answer}").unwrap();
    }
    written.push_str(&capture.text());
    while let Ok(signal) = signals.try_recv() {
        writeln!(written, "{signal:?}").unwrap();
    }
    let stored: Vec<String> = sqlx::query_scalar(
        "SELECT message FROM events.event_log UNION ALL \
         SELECT action || ' ' || change::text FROM events.audit_log",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    for row in &stored {
        writeln!(written, "{row}").unwrap();
    }
    assert!(
        stored
            .iter()
            .any(|row| row.contains("agent.sign_in.remove")),
        "the removal wrote its entry: {stored:?}"
    );
    assert!(
        !written.contains(MARKER),
        "a log line, event, error, audit entry or answer holds the sign-in"
    );
}
