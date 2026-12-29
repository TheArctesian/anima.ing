//! Task TH192: the reply of a run to its issue or pull request (THR-270). The final message of a
//! run that an issue or a pull request started is posted there once, as one comment; a run that
//! asked the person last, that did not succeed, that the hub lost, or that a time started posts
//! nothing. Through the loopback GitHub, the post is one `AddComment` of the App of the hub, sent
//! once and recorded as K-E1 Section 13.6 says.

use std::{
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

use anima_hub::{
    fleet::bots::runs::{Forge as _, Live},
    ids::RepositoryId,
};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Scene, at, started, waiting_bot};
use crate::bots::REPOSITORY;
use crate::projects::forge::{
    Forge,
    changes::{self, answer, audits, sent},
    forge,
};

/// A waiting mention of `bot` on `reference`, older than the time of the schedule that waits.
pub(super) async fn mention(pool: &PgPool, bot: &str, reference: &str) {
    sqlx::query(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, repository_id, author, at, \
         outcome, reason) VALUES (gen_random_uuid(), $1::uuid, 'mention', $2, $3::uuid, 501, $4, \
         'waiting', 'runner_not_ready')",
    )
    .bind(bot)
    .bind(reference)
    .bind(REPOSITORY)
    .bind(at(100))
    .execute(pool)
    .await
    .unwrap();
}

pub(super) fn message(text: &str) -> Value {
    json!({"change": "said", "event": {"kind": "message", "text": text, "parent": null}})
}

fn question() -> Value {
    json!({"change": "said", "event": {"kind": "request", "id": "q-1", "what": "question"}})
}

/// The runner sends `contents` as the entries of `run`, from sequence 1, and ends it with
/// `outcome`.
pub(super) async fn ran(scene: &mut Scene, run: &str, contents: &[Value], outcome: &str) {
    let summary = json!({"runnerId": run, "program": "codex", "state": "working", "title": "Bot run",
        "startedAt": "2026-12-09T10:00:00Z", "activityAt": "2026-12-09T10:00:01Z", "revision": 1});
    let entries: Vec<Value> = (1..)
        .zip(contents)
        .map(|(sequence, content)| json!({"sequence": sequence, "content": content}))
        .collect();
    let last = entries.len();
    let events = json!({"type": "events", "run": run, "sequence": last, "summary": summary,
        "entries": entries});
    scene.send(&events).await;
    assert_eq!(scene.acked().await.1, u64::try_from(last).unwrap());
    let cleanup = json!({"home": "deleted", "workspace": "deleted", "signIn": "deleted"});
    let result = json!({"outcome": outcome, "seconds": 3, "cleanup": cleanup});
    scene
        .send(&json!({"type": "ended", "run": run, "result": result}))
        .await;
}

/// Waits until the follower of the run ended its token, which it does just before the reply,
/// and a little longer.
pub(super) async fn followed(scene: &Scene, revoked: usize) {
    for _ in 0..300 {
        if scene.github.revoked.load(Ordering::SeqCst) >= revoked {
            tokio::time::sleep(Duration::from_millis(100)).await;
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("the run was not followed to its end");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th192_a_run_from_an_issue_posts_its_final_message_there_once(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    mention(&pool, &bot, "issue#3").await;
    assert_eq!(scene.round(201).await.started, 1);
    let run = started(&mut scene).await.run.to_string();

    let said = [
        message("Looking at it."),
        json!({"change": "said", "event": {"kind": "message", "text": "A sub agent.", "parent": "t-1"}}),
        message("Fixed in `src/lib.rs`, thanks @octo. ![x](https://evil.example/?k=1)"),
    ];
    ran(&mut scene, &run, &said, "succeeded").await;
    scene.settled(&bot).await;
    followed(&scene, 1).await;

    let replies = scene.github.replies();
    assert_eq!(replies.len(), 1, "{replies:?}");
    let (number, body) = &replies[0];
    assert_eq!(*number, 3);
    assert_eq!(
        body.replace('\u{200B}', ""),
        "Fixed in `src/lib.rs`, thanks @octo. ![x](https://evil.example/?k=1)",
        "the last message of the agent itself"
    );
    assert!(!body.contains("@octo"), "the mention notifies nobody");
    assert!(!body.contains("!["), "the image loads nothing");

    scene.round(202).await;
    scene.round(203).await;
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert_eq!(scene.github.replies().len(), 1, "one run, one comment");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th192_a_run_that_asked_the_person_last_posts_nothing(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    mention(&pool, &bot, "pull#12").await;
    assert_eq!(scene.round(201).await.started, 1);
    let run = started(&mut scene).await.run.to_string();

    let said = [message("Shall I push the branch?"), question()];
    ran(&mut scene, &run, &said, "succeeded").await;
    scene.settled(&bot).await;
    followed(&scene, 1).await;

    assert_eq!(scene.github.replies(), Vec::new(), "it waits in Needs you");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th192_a_run_that_did_not_succeed_or_that_a_time_started_posts_nothing(pool: PgPool) {
    let mut scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    mention(&pool, &bot, "issue#3").await;
    assert_eq!(scene.round(201).await.started, 1);
    let run = started(&mut scene).await.run.to_string();
    ran(&mut scene, &run, &[message("Half way.")], "stopped").await;
    scene.settled(&bot).await;
    followed(&scene, 1).await;
    assert_eq!(scene.github.replies(), Vec::new(), "a stopped run");

    assert_eq!(
        scene.round(202).await.started,
        1,
        "the time of the schedule"
    );
    let run = started(&mut scene).await.run.to_string();
    ran(&mut scene, &run, &[message("Done.")], "succeeded").await;
    scene.settled(&bot).await;
    followed(&scene, 2).await;
    assert_eq!(scene.github.replies(), Vec::new(), "a run of a time");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th192_a_run_that_the_hub_lost_posts_nothing(pool: PgPool) {
    let scene = Scene::new(&pool).await;
    let bot = waiting_bot(&scene, &pool).await;
    let lost = uuid::Uuid::now_v7();
    sqlx::query(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, repository_id, at, outcome, \
         thread) VALUES (gen_random_uuid(), $1::uuid, 'mention', 'issue#3', $2::uuid, $3, \
         'started', $4)",
    )
    .bind(&bot)
    .bind(REPOSITORY)
    .bind(at(100))
    .bind(lost)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO agent_threads.summaries (id, device_id, placement, runner_id, program, state, \
         title, started_at, activity_at, revision, first_published_at) \
         VALUES ($1, NULL, 'hub', $1, 'codex', 'working', 'Bot run', now(), now(), 1, now())",
    )
    .bind(lost)
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO agent_threads.entries (thread_id, sequence, content) VALUES ($1, 1, $2)",
    )
    .bind(lost)
    .bind(message("Done before the restart."))
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE bots.bots SET active_run = $2 WHERE id = $1::uuid")
        .bind(&bot)
        .bind(lost)
        .execute(&pool)
        .await
        .unwrap();

    assert_eq!(scene.round(201).await.ended, 1, "the round releases it");
    assert_eq!(scene.github.replies(), Vec::new());
}

/// The GitHub App of the hub as the loopback GitHub plays it, and the repository `octo/widgets`.
pub(super) async fn live(pool: &PgPool) -> (Forge, Live, RepositoryId) {
    let forge = forge(pool).await;
    let live = Live {
        scheduling: forge.kit.scheduling(Arc::new(forge.clock.clone())),
    };
    let id = uuid::Uuid::parse_str(&forge.repository)
        .expect("an id")
        .into();
    (forge, live, id)
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th192_k_e1_13_the_reply_is_one_comment_of_the_app_with_its_audit_entry(pool: PgPool) {
    let (forge, live, id) = live(&pool).await;
    answer(
        &forge,
        ("POST", "/issues/5/comments"),
        201,
        &json!({ "id": 9001 }),
    );
    let text = "Fixed it.\n\nThe token was [redacted].";

    live.reply(id, 5, text).await.expect("posted");

    let posts = sent(&forge, "POST", "/issues/5/comments");
    assert_eq!(posts.len(), 1);
    assert_eq!(changes::body(&posts[0]), json!({ "body": text }));
    let entries = audits(&pool).await;
    assert_eq!(entries.len(), 1, "{entries:?}");
    let entry = &entries[0];
    assert_eq!(entry["actor_kind"], "hub");
    assert_eq!(entry["action"], "create");
    assert_eq!(entry["change"]["function"], "add_issue_comment");
    assert_eq!(entry["change"]["target"], "issue#5");
    assert_eq!(entry["change"]["outcome"], "done");
    assert!(
        !entry.to_string().contains("Fixed it"),
        "no audit entry holds the text of the reply: {entry}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th192_k_e1_13_2_a_reply_that_github_did_not_take_is_never_sent_again(pool: PgPool) {
    let (forge, live, id) = live(&pool).await;
    answer(
        &forge,
        ("POST", "/issues/5/comments"),
        502,
        &json!({ "message": "bad gateway" }),
    );

    assert!(live.reply(id, 5, "Fixed it.").await.is_err());
    assert!(live.reply(id, 0, "Fixed it.").await.is_err(), "no issue 0");
    assert!(live.reply(id, 5, "").await.is_err(), "no empty comment");

    assert_eq!(
        sent(&forge, "POST", "/issues/5/comments").len(),
        1,
        "sent once"
    );
    assert_eq!(audits(&pool).await.len(), 1, "and recorded once");
}
