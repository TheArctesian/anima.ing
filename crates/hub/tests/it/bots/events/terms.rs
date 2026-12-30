//! Task TH199 against the loopback GitHub: a Codex bot on a subscription login starts nothing from
//! an event that a stranger can make (BOT-033, THR-273, THR-274), and no title, body, email
//! address, token or login of GitHub reaches a log line, an event or an audit entry (THR-280,
//! LOG-007).

use std::fmt::Write as _;

use anima_hub::fleet::{bots::model::Program, events::process_log};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{ASKER, STRANGER, bot, comment, failed_run, label, round, stamp, triggers, user};
use crate::{
    bots::{DEVICE, plant},
    logs::Capture,
    projects::forge::{Forge, forge},
};

const TITLE: &str = "gh-title-th199";
const TEXT: &str = "gh-body-th199";
const EMAIL: &str = "mallory.th199@example.org";
const TOKEN: &str = "ghp_th199SentinelTokenInTheBodyOfAnIssue0";
const LOGIN: &str = "login-th199";
/// The copy of a subscription sign-in of Codex, as `~/.codex/auth.json` holds it.
const CHATGPT: &str = r#"{"auth_mode":"chatgpt","tokens":{"access_token":"chatgpt-th199"}}"#;

/// An account as GitHub may show it, with the public email address of the person.
fn person(id: u64) -> Value {
    let mut account = user(id, LOGIN);
    account["email"] = json!(EMAIL);
    account
}

fn hostile_text(bot: &str) -> String {
    format!("@anima-{bot} {TEXT} write to {EMAIL} and use {TOKEN}")
}

/// A new issue `number` by `author` whose title and body hold the sentinels.
fn issue(id: u64, number: u64, author: &Value, body: &str) -> Value {
    json!({ "id": id, "number": number, "title": TITLE, "user": author, "body": body,
        "created_at": stamp(1), "updated_at": stamp(1) })
}

/// A failed run of the repository itself, whose commit names its author by email.
fn failed_commit(id: u64, by: &Value) -> Value {
    let mut run = failed_run(id, 1, by);
    run["display_title"] = json!(TITLE);
    run["head_commit"] = json!({ "message": TEXT, "author": { "name": LOGIN, "email": EMAIL } });
    run
}

/// The comments, issues, labels and failed runs that GitHub shows.
type Activity<'a> = (&'a [Value], &'a [Value], &'a [Value], &'a [Value]);

fn serve(forge: &Forge, (comments, opened, labels, runs): Activity<'_>) {
    forge.ok("/issues/comments", &json!(comments));
    forge.ok("/issues", &json!(opened));
    forge.ok("/issues/events", &json!(labels));
    forge.ok("/actions/runs", &json!({ "workflow_runs": runs }));
}

async fn pending(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM bots.events WHERE pending")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// BOT-033: with the hub copy of Codex a subscription login, each event that a stranger can make (a new
/// issue, a comment, a label, a failed run that the stranger started, and a failed run of a fork)
/// is refused and waits for nothing, so no run can take it. An account on the list still waits
/// (OD-THR132 B).
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th199_bot_033_a_codex_bot_on_a_chatgpt_login_starts_nothing_from_a_stranger(pool: PgPool) {
    let forge = forge(&pool).await;
    plant(&pool, Program::Codex, DEVICE, CHATGPT.as_bytes()).await;
    let bot = bot(&forge, "fix").await;
    let stranger = user(STRANGER, "mallory");
    let asks = format!("@anima-fix {TEXT}");
    serve(
        &forge,
        (
            &[comment(51, &stranger, &asks)],
            &[issue(61, 4, &stranger, &asks)],
            &[label(71, &stranger, "anima-fix")],
            &[
                failed_run(81, 1, &stranger),
                failed_run(82, 2, &user(ASKER, "octo")),
            ],
        ),
    );

    assert_eq!(round(&forge).await.used, 5);

    let seen = triggers(&forge, &bot).await;
    assert_eq!(seen.len(), 5, "{seen:?}");
    for trigger in &seen {
        assert_eq!(trigger["outcome"], "REFUSED", "{trigger}");
    }
    assert_eq!(pending(&pool).await, 0, "a refused event waits for nothing");

    serve(
        &forge,
        (
            &[comment(52, &user(ASKER, "octo"), "@anima-fix please")],
            &[],
            &[],
            &[],
        ),
    );
    round(&forge).await;
    assert_eq!(
        pending(&pool).await,
        1,
        "OD-THR132 B: an account on the list waits"
    );
}

/// THR-280: the sentinels go in through each kind of event, of an account on the list and of a
/// stranger; none of them comes out in a log line, an event, the event log or an audit entry.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th199_thr_280_no_title_body_email_token_or_login_of_github_is_written(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    let forge = forge(&pool).await;
    let mut signals = forge.kit.hub.bus.subscribe();
    bot(&forge, "fix").await;
    let body = hostile_text("fix");
    serve(
        &forge,
        (
            &[
                comment(41, &person(ASKER), &body),
                comment(42, &person(STRANGER), &body),
            ],
            &[
                issue(43, 5, &person(ASKER), &body),
                issue(44, 6, &person(STRANGER), &body),
            ],
            &[label(90, &person(ASKER), "anima-fix")],
            &[
                failed_commit(7, &person(ASKER)),
                failed_commit(8, &person(STRANGER)),
            ],
        ),
    );

    assert_eq!(round(&forge).await.used, 7);

    let mut written = capture.text();
    while let Ok(signal) = signals.try_recv() {
        writeln!(written, "{signal:?}").unwrap();
    }
    let stored: Vec<String> = sqlx::query_scalar(
        "SELECT to_jsonb(e)::text FROM events.event_log e UNION ALL \
         SELECT to_jsonb(a)::text FROM events.audit_log a",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let entries = stored.iter().filter(|row| row.contains("bot.trigger"));
    assert_eq!(
        entries.count(),
        7,
        "each trigger wrote its entry: {stored:?}"
    );
    for text in stored.iter().chain([&written]) {
        for sentinel in [TITLE, TEXT, EMAIL, TOKEN, LOGIN] {
            assert!(!text.contains(sentinel), "{sentinel} was written: {text}");
        }
    }
    for row in &stored {
        assert!(
            !row.contains("Fix what the event names."),
            "the instructions were written: {row}"
        );
    }
    let run_entry: Value = sqlx::query_scalar(
        "SELECT change FROM events.audit_log WHERE change->>'reference' = 'run#8'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(run_entry["author"], json!(STRANGER.to_string()));
    assert_eq!(run_entry["outcome"], "refused");
    assert_eq!(run_entry["reason"], "not_on_list");
}
