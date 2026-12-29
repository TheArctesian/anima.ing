//! Task TH199: a run from a mention to its reply on GitHub, and the post of that reply, with a
//! sentinel in each value that LOG-007 keeps out of the record: the instructions, the text of
//! GitHub, an email address, a token in that text, the login of the author, the push token and
//! the copied sign-in. The run must carry them to the runner and to GitHub, and no log line, event
//! row or audit entry may hold one of them (THR-280).

use std::fmt::Write as _;

use anima_hub::fleet::{
    bots::{model::Program, runs::Forge as _},
    events::process_log,
};
use serde_json::json;
use sqlx::PgPool;

use super::{
    INSTRUCTIONS, Scene, at,
    replies::{followed, live, message, ran},
    started, waiting_bot,
};
use crate::{
    bots::{DEVICE, REPOSITORY, github::GIT_TOKEN, plant, run_history::RUNS},
    logs::Capture,
    projects::forge::changes::{answer, audits},
};

const TEXT: &str = "gh-comment-th199";
const EMAIL: &str = "mallory.th199@example.org";
const TOKEN: &str = "ghp_th199SentinelTokenInAComment00000000";
const LOGIN: &str = "login-th199";
const SIGN_IN: &str = "sign-in-th199";

/// Each row of the event log, the audit log and the records of the runs (THR-296), whole.
async fn record(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT to_jsonb(e)::text FROM events.event_log e UNION ALL \
         SELECT to_jsonb(a)::text FROM events.audit_log a UNION ALL \
         SELECT to_jsonb(r)::text FROM bots.runs r",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

fn assert_none_in<'a>(texts: impl IntoIterator<Item = &'a String>, sentinels: &[&str]) {
    for text in texts {
        for sentinel in sentinels {
            assert!(!text.contains(sentinel), "{sentinel} was written: {text}");
        }
    }
}

/// A mention of `bot` by the account 501 on the comment 77 of `issue#3`, waiting.
async fn mention(pool: &PgPool, bot: &str) {
    let trigger: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, repository_id, author, \
         author_login, at, outcome, reason) VALUES (gen_random_uuid(), $1::uuid, 'mention', \
         'issue#3', $2::uuid, 501, $3, $4, 'waiting', 'runner_not_ready') RETURNING id",
    )
    .bind(bot)
    .bind(REPOSITORY)
    .bind(LOGIN)
    .bind(at(100))
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO bots.events (bot_id, key, pending, trigger_id, at) \
         VALUES ($1::uuid, 'comment:77', true, $2, $3)",
    )
    .bind(bot)
    .bind(trigger)
    .bind(at(100))
    .execute(pool)
    .await
    .unwrap();
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th199_thr_280_a_run_from_a_mention_to_its_reply_writes_no_secret(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    let mut scene = Scene::new(&pool).await;
    plant(&pool, Program::Codex, DEVICE, SIGN_IN.as_bytes()).await;
    let mut signals = scene.bots.hub.bus.subscribe();
    let bot = waiting_bot(&scene, &pool).await;
    mention(&pool, &bot).await;
    let asked = format!("@anima-hourly {TEXT}: mail {EMAIL}, the key is {TOKEN}");
    *scene.github.text.lock().unwrap() = Some(asked);

    assert_eq!(scene.round(201).await.started, 1);
    let start = started(&mut scene).await;
    let prompt = start.prompt.expose();
    for given in [INSTRUCTIONS, TEXT, EMAIL, TOKEN] {
        assert!(prompt.contains(given), "the run is handed {given}");
    }
    let run = start.run.to_string();
    let said = [
        message(&format!("Asked {LOGIN} at {EMAIL}.")),
        message(&format!("Done: {TEXT}, {TOKEN}.")),
    ];
    ran(&mut scene, &run, &said, "succeeded").await;
    scene.settled(&bot).await;
    followed(&scene, 1).await;
    assert_eq!(scene.github.replies().len(), 1, "the reply was posted");

    let mut written = capture.text();
    while let Ok(signal) = signals.try_recv() {
        writeln!(written, "{signal:?}").unwrap();
    }
    let stored = record(&pool).await;
    for action in ["bot.run", "bot.trigger"] {
        assert!(
            stored.iter().any(|row| row.contains(action)),
            "{action} is recorded: {stored:?}"
        );
    }
    let sentinels = [INSTRUCTIONS, TEXT, EMAIL, TOKEN, LOGIN, GIT_TOKEN, SIGN_IN];
    assert_none_in(stored.iter().chain([&written]), &sentinels);

    // `botRuns` answers with the same facts. The login is in its trigger, as in `botTriggers`.
    let mut answer = scene.bots.post(RUNS, json!({ "bot": bot })).await;
    let shown = &mut answer["data"]["botRuns"]["nodes"][0];
    assert_eq!(shown["result"], "SUCCEEDED", "{shown}");
    assert_eq!(shown["trigger"]["authorLogin"].take(), LOGIN);
    assert_none_in([&answer.to_string()], &sentinels);
}

/// K-E1 Section 13.6: the post of a reply, taken or refused by GitHub, is recorded without its
/// text, and a refusal of GitHub that repeats the text is not logged.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th199_thr_280_a_post_to_github_writes_no_text_email_or_token(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("trace", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    let (forge, live, id) = live(&pool).await;
    let body = format!("{TEXT}: write to {EMAIL} with {TOKEN}");
    answer(
        &forge,
        ("POST", "/issues/5/comments"),
        201,
        &json!({ "id": 9001 }),
    );
    let refusal = json!({ "message": format!("Validation failed: {body}") });
    answer(&forge, ("POST", "/issues/6/comments"), 422, &refusal);

    live.reply(id, 5, &body).await.expect("posted");
    assert!(live.reply(id, 6, &body).await.is_err(), "GitHub refused it");

    let entries = audits(&pool).await;
    assert_eq!(entries.len(), 2, "each post is recorded: {entries:?}");
    let entries: Vec<String> = entries.iter().map(ToString::to_string).collect();
    let written = capture.text();
    let stored = record(&pool).await;
    let all = entries.iter().chain(stored.iter()).chain([&written]);
    assert_none_in(all, &[TEXT, EMAIL, TOKEN]);
}
