//! Task TH191 against the loopback GitHub: the events of a repository start the bots of its
//! project only through "Who may ask", one time each, and no text of GitHub leaves the reader
//! (THR-267 to THR-269, THR-280; OD-THR129, OD-THR130).

mod making;
mod opened;
mod terms;

use std::sync::Arc;

use anima_hub::fleet::bots::events::{Round, Watching};
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;

use self::making::bot_of;
use crate::{
    hub::{set_code, start},
    projects::forge::{Forge, NAME, forge},
};

const ASKER: u64 = 501;
const STRANGER: u64 = 999;

const TRIGGERS: &str = "query($bot: ID!) { botTriggers(bot: $bot, first: 100) { nodes { \
    kind reference author authorLogin outcome reason } } }";

/// A bot of the project of `octo/widgets` that listens to a mention, a label and a failed run,
/// with `ASKER` on its list.
async fn bot(forge: &Forge, name: &str) -> String {
    bot_of(forge, name, &["MENTION", "LABEL", "FAILED_WORKFLOW_RUN"]).await
}

fn stamp(minutes: i64) -> String {
    (start() + TimeDelta::minutes(minutes)).to_rfc3339()
}

fn user(id: u64, login: &str) -> Value {
    json!({ "id": id, "login": login, "type": "User" })
}

fn comment(id: u64, author: &Value, body: &str) -> Value {
    json!({ "id": id, "user": author, "body": body,
        "issue_url": format!("https://api.github.com/repos/{NAME}/issues/3"),
        "html_url": format!("https://github.com/{NAME}/issues/3#issuecomment-{id}"),
        "created_at": stamp(1), "updated_at": stamp(1) })
}

fn label(id: u64, actor: &Value, name: &str) -> Value {
    json!({ "id": id, "event": "labeled", "actor": actor, "label": { "name": name },
        "issue": { "number": 12, "pull_request": { "url": "x" } }, "created_at": stamp(1) })
}

fn failed_run(id: u64, head: u64, by: &Value) -> Value {
    json!({ "id": id, "run_attempt": 1, "conclusion": "failure", "repository": { "id": 1 },
        "head_repository": { "id": head }, "actor": by, "triggering_actor": by,
        "created_at": stamp(1), "updated_at": stamp(1) })
}

fn github(forge: &Forge, comments: &[Value], labels: &[Value], runs: &[Value]) {
    forge.ok("/issues/comments", &json!(comments));
    forge.ok("/issues", &json!([]));
    forge.ok("/issues/events", &json!(labels));
    forge.ok("/actions/runs", &json!({ "workflow_runs": runs }));
}

async fn round(forge: &Forge) -> Round {
    forge.clock.advance(120);
    let watching = Watching {
        scheduling: forge.kit.scheduling(Arc::new(forge.clock.clone())),
    };
    watching.round().await.expect("a round")
}

async fn triggers(forge: &Forge, bot: &str) -> Vec<Value> {
    let page = forge.kit.post(TRIGGERS, json!({ "bot": bot })).await;
    let mut nodes = page["data"]["botTriggers"]["nodes"]
        .as_array()
        .unwrap_or_else(|| panic!("no triggers: {page}"))
        .clone();
    nodes.sort_by_key(|node| node["reference"].to_string());
    nodes
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th191_a_mention_a_label_and_a_failed_run_by_an_account_on_the_list_wait(pool: PgPool) {
    let forge = forge(&pool).await;
    let bot = bot(&forge, "fix").await;
    github(
        &forge,
        &[comment(11, &user(ASKER, "octo"), "@anima-fix please look")],
        &[label(70, &user(ASKER, "octo"), "anima-fix")],
        &[failed_run(123_456, 1, &user(ASKER, "octo"))],
    );

    let done = round(&forge).await;

    assert_eq!(done.used, 3, "{done:?}");
    let seen = triggers(&forge, &bot).await;
    let expected = json!([
        { "kind": "MENTION", "reference": "issue#3", "author": "501", "authorLogin": "octo",
          "outcome": "WAITING", "reason": "TERMS_NOT_CONFIRMED" },
        { "kind": "LABEL", "reference": "pull#12", "author": "501", "authorLogin": "octo",
          "outcome": "WAITING", "reason": "TERMS_NOT_CONFIRMED" },
        { "kind": "FAILED_WORKFLOW_RUN", "reference": "run#123456", "author": null,
          "authorLogin": null, "outcome": "WAITING", "reason": "TERMS_NOT_CONFIRMED" },
    ]);
    assert_eq!(json!(seen), expected);
    let reads = forge.heard("/issues/comments");
    assert!(
        reads[0].contains("since=2030-05-05T12%3A00%3A00Z"),
        "the first read starts when the bot was made: {reads:?}"
    );

    let again = round(&forge).await;

    assert_eq!(again.used, 0, "a second delivery starts nothing: {again:?}");
    assert_eq!(triggers(&forge, &bot).await.len(), 3);
    let pending: i64 = sqlx::query_scalar("SELECT count(*) FROM bots.events WHERE pending")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(pending, 3);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th191_an_account_off_the_list_a_copied_login_and_a_fork_start_no_run(pool: PgPool) {
    let forge = forge(&pool).await;
    let bot = bot(&forge, "fix").await;
    github(
        &forge,
        &[comment(21, &user(STRANGER, "octo"), "@anima-fix I am octo")],
        &[label(80, &user(STRANGER, "mallory"), "anima-fix")],
        &[failed_run(9, 2, &user(ASKER, "octo-now"))],
    );

    assert_eq!(round(&forge).await.used, 3);

    let seen = triggers(&forge, &bot).await;
    let outcomes: Vec<(&str, &str, &str)> = (seen.iter())
        .map(|t| {
            let field = |name: &str| t[name].as_str().unwrap_or("");
            (field("kind"), field("outcome"), field("reason"))
        })
        .collect();
    assert_eq!(
        outcomes,
        [
            ("MENTION", "REFUSED", "NOT_ON_LIST"),
            ("LABEL", "REFUSED", "NOT_ON_LIST"),
            ("FAILED_WORKFLOW_RUN", "REFUSED", "FORK"),
        ]
    );
    assert_eq!(seen[0]["author"], json!(STRANGER.to_string()));
    assert_eq!(
        (&seen[2]["author"], &seen[2]["authorLogin"]),
        (&json!(ASKER.to_string()), &json!("octo-now")),
        "a refused failed run names the account that caused it (THR-268, R-769)"
    );
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM bots.events WHERE pending")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(kept, 0, "a refused event waits for nothing");
    let login: Option<String> = sqlx::query_scalar("SELECT login FROM bots.askers")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(
        login.as_deref(),
        Some("octo-now"),
        "only the events of the account itself name its login, never a copy by a stranger"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th191_a_paused_bot_counts_the_event_as_skipped(pool: PgPool) {
    let forge = forge(&pool).await;
    let bot = bot(&forge, "fix").await;
    let paused = forge
        .kit
        .post(
            "mutation($id: ID!) { pauseBot(id: $id) { id } }",
            json!({ "id": bot }),
        )
        .await;
    assert!(paused["errors"].is_null(), "{paused}");
    github(
        &forge,
        &[comment(31, &user(ASKER, "octo"), "@anima-fix now")],
        &[],
        &[],
    );

    assert_eq!(round(&forge).await.used, 1);

    let seen = triggers(&forge, &bot).await;
    assert_eq!(seen[0]["outcome"], "SKIPPED");
    assert_eq!(seen[0]["reason"], "PAUSED");
    let read = forge
        .kit
        .post(
            "query($id: ID!) { bot(id: $id) { skippedWhilePaused } }",
            json!({ "id": bot }),
        )
        .await;
    assert_eq!(read["data"]["bot"]["skippedWhilePaused"], 1, "{read}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th191_a_bot_keeps_at_most_20_pending_events(pool: PgPool) {
    let forge = forge(&pool).await;
    let bot = bot(&forge, "fix").await;
    let comments: Vec<Value> = (1..=21)
        .map(|id| comment(id, &user(ASKER, "octo"), "@anima-fix one more"))
        .collect();
    github(&forge, &comments, &[], &[]);

    assert_eq!(round(&forge).await.used, 21);

    let seen = triggers(&forge, &bot).await;
    let refused: Vec<&Value> = (seen.iter())
        .filter(|t| t["reason"] == "PENDING_FULL")
        .collect();
    assert_eq!(refused.len(), 1, "{seen:?}");
}

/// TH198: each event of an account that is not on the list writes a trigger, an event row and an
/// audit entry, with no cap and no retention (THR-265 caps only the waiting events), so a stranger
/// who comments on a public repository grew three tables of the hub without end. It failed before
/// the fix: past `REFUSED_MOST` refusals of strangers in an hour, only the key of the event is kept.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th198_the_refused_events_of_a_stranger_are_bounded(pool: PgPool) {
    let forge = forge(&pool).await;
    let _bot = bot(&forge, "fix").await;
    let flood: Vec<Value> = (1..=100)
        .map(|id| comment(id, &user(STRANGER, "mallory"), "@anima-fix hi"))
        .collect();
    github(&forge, &flood, &[], &[]);
    round(&forge).await;
    let kept: i64 = sqlx::query_scalar(REFUSED).fetch_one(&pool).await.unwrap();
    assert!(kept <= 20, "{kept} refused triggers kept from one stranger");
}

const REFUSED: &str = "SELECT count(*) FROM bots.triggers WHERE outcome = 'refused'";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn ext_022_the_hub_reads_no_repository_for_a_bot_while_code_is_off(pool: PgPool) {
    let forge = forge(&pool).await;
    bot(&forge, "fix").await;
    github(&forge, &[], &[], &[]);
    let watching = Watching {
        scheduling: forge.kit.scheduling(Arc::new(forge.clock.clone())),
    };
    for (on, repositories) in [(false, 0), (true, 1)] {
        set_code(&pool, on).await;
        let round = watching.round_while_on().await.expect("a round");
        assert_eq!(round.repositories, repositories, "Code on: {on}");
    }
}
