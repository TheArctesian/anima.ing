//! Task TH225 against the loopback GitHub: an issue or a pull request that an account of "Who may
//! ask" opened starts a run of a bot that listens to it; one that a different account opened, or a
//! pull request from a fork, starts none (THR-294, THR-268).

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{ASKER, STRANGER, bot_of, round, stamp, triggers, user};
use crate::projects::forge::{Forge, NAME, forge};

/// GitHub's numeric ID of `octo/widgets` in the loopback GitHub.
const OURS: u64 = 1;
const FORK: u64 = 2;

fn opened(id: u64, number: u64, author: &Value, pull: bool) -> Value {
    let mut item = json!({ "id": id, "number": number, "user": author, "body": "Please look.",
        "created_at": stamp(1), "updated_at": stamp(1) });
    if pull {
        item["pull_request"] =
            json!({ "url": format!("https://api.github.com/repos/{NAME}/pulls/{number}") });
    }
    item
}

fn sides(number: u64, head: Option<u64>) -> Value {
    json!({ "number": number, "head": { "repo": head.map(|id| json!({ "id": id })) },
        "base": { "repo": { "id": OURS } } })
}

fn github(forge: &Forge, opened: &[Value], pulls: &[Value]) {
    forge.ok("/issues/comments", &json!([]));
    forge.ok("/issues", &json!(opened));
    forge.ok("/pulls", &json!(pulls));
}

async fn listening(forge: &Forge) -> String {
    bot_of(forge, "look", &["ISSUE_OPENED", "PULL_REQUEST_OPENED"]).await
}

fn outcomes(seen: &[Value]) -> Vec<(String, String, String)> {
    (seen.iter())
        .map(|t| {
            let field = |name: &str| t[name].as_str().unwrap_or("").to_owned();
            (field("kind"), field("reference"), field("outcome"))
        })
        .collect()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th225_an_issue_and_a_pull_request_opened_by_an_asker_wait_for_a_run(pool: PgPool) {
    let forge = forge(&pool).await;
    let bot = listening(&forge).await;
    let asker = user(ASKER, "octo");
    github(
        &forge,
        &[opened(900, 4, &asker, false), opened(901, 5, &asker, true)],
        &[sides(5, Some(OURS))],
    );

    let done = round(&forge).await;

    assert_eq!(done.used, 2, "{done:?}");
    let seen = triggers(&forge, &bot).await;
    let expected = json!([
        { "kind": "ISSUE_OPENED", "reference": "issue#4", "author": "501", "authorLogin": "octo",
          "outcome": "WAITING", "reason": "TERMS_NOT_CONFIRMED" },
        { "kind": "PULL_REQUEST_OPENED", "reference": "pull#5", "author": "501",
          "authorLogin": "octo", "outcome": "WAITING", "reason": "TERMS_NOT_CONFIRMED" },
    ]);
    assert_eq!(json!(seen), expected);
    let pending: i64 = sqlx::query_scalar("SELECT count(*) FROM bots.events WHERE pending")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(pending, 2);
    assert_eq!(
        round(&forge).await.used,
        0,
        "an opening is used one time only"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th225_an_opening_by_a_stranger_or_a_pull_request_from_a_fork_starts_no_run(pool: PgPool) {
    let forge = forge(&pool).await;
    let bot = listening(&forge).await;
    let stranger = user(STRANGER, "mallory");
    let asker = user(ASKER, "octo");
    github(
        &forge,
        &[
            opened(910, 6, &stranger, false),
            opened(911, 7, &stranger, true),
            opened(912, 8, &asker, true),
            opened(913, 9, &asker, true),
        ],
        &[sides(7, Some(OURS)), sides(8, Some(FORK)), sides(9, None)],
    );

    assert_eq!(round(&forge).await.used, 4);

    let seen = triggers(&forge, &bot).await;
    let refused =
        |kind: &str, reference: &str| (kind.to_owned(), reference.to_owned(), "REFUSED".to_owned());
    assert_eq!(
        outcomes(&seen),
        [
            refused("ISSUE_OPENED", "issue#6"),
            refused("PULL_REQUEST_OPENED", "pull#7"),
            refused("PULL_REQUEST_OPENED", "pull#8"),
            refused("PULL_REQUEST_OPENED", "pull#9"),
        ]
    );
    let reasons: Vec<&str> = seen
        .iter()
        .map(|t| t["reason"].as_str().unwrap_or(""))
        .collect();
    assert_eq!(reasons, ["NOT_ON_LIST", "NOT_ON_LIST", "FORK", "FORK"]);
    let pending: i64 = sqlx::query_scalar("SELECT count(*) FROM bots.events WHERE pending")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(pending, 0, "a refused opening waits for nothing");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th225_no_pull_request_passes_while_its_sides_cannot_be_read(pool: PgPool) {
    let forge = forge(&pool).await;
    let bot = listening(&forge).await;
    forge.ok(
        "/issues",
        &json!([opened(920, 10, &user(ASKER, "octo"), true)]),
    );
    forge.reply("/pulls", crate::projects::forge::reply(502, &[], "{}"));

    assert_eq!(round(&forge).await.used, 0);
    assert_eq!(triggers(&forge, &bot).await, Vec::<Value>::new());

    forge.ok("/pulls", &json!([sides(10, Some(OURS))]));
    assert_eq!(
        round(&forge).await.used,
        1,
        "the next round reads the opening again"
    );
}
