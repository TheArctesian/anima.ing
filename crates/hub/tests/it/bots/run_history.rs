//! `botRuns` (THR-296, task TH234): the read of the records of the runs. How each record is written
//! is in `runs/records.rs` and `runs/nodes/results.rs`.

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Bots, DEVICE, PROJECT, REPOSITORY, code};

pub const RUNS: &str = "query($bot: ID!, $result: BotRunResult, $first: Int! = 20, \
    $after: String) { botRuns(bot: $bot, result: $result, first: $first, after: $after) { \
    nodes { id bot trigger { id kind reference repositoryId author authorLogin at outcome reason \
    thread } thread deviceId startedAt endedAt result reason } \
    pageInfo { hasNextPage endCursor } } }";

/// The ID of the run number `number`.
fn run(number: u32) -> String {
    format!("0190c000-0000-7000-8000-{number:012}")
}

/// A record of run `number` of `bot`, started `minute` minutes after midnight; `end` is its result
/// and its reason, and it lasts 90 seconds.
async fn record(pool: &PgPool, bot: &str, (number, minute): (u32, i32), end: Option<(&str, &str)>) {
    sqlx::query(
        "INSERT INTO bots.runs (run, bot_id, thread, started_at, ended_at, result, reason) \
         SELECT $1::uuid, $2::uuid, $1::uuid, at, \
                CASE WHEN $4::text IS NULL THEN NULL ELSE at + interval '90 seconds' END, $4, $5 \
         FROM (SELECT timestamptz '2030-05-05 00:00Z' + $3 * interval '1 minute' AS at) AS time",
    )
    .bind(run(number))
    .bind(bot)
    .bind(minute)
    .bind(end.map(|(result, _)| result))
    .bind(end.map(|(_, reason)| reason))
    .execute(pool)
    .await
    .unwrap();
}

async fn bot(bots: &Bots, name: &str) -> String {
    let made = bots.make(name, "Read the runs.").await;
    made["id"].as_str().unwrap().to_owned()
}

/// The nodes of the first page for `variables`.
async fn nodes(bots: &Bots, variables: Value) -> Vec<Value> {
    let page = bots.post(RUNS, variables).await;
    let nodes = page["data"]["botRuns"]["nodes"].as_array().cloned();
    nodes.unwrap_or_else(|| panic!("no page: {page}"))
}

/// The run IDs of each page of two, until no page follows.
async fn paged(bots: &Bots, bot: &str, result: Option<&str>) -> Vec<Vec<Value>> {
    let mut pages = Vec::new();
    let mut after = Value::Null;
    loop {
        let variables = json!({ "bot": bot, "result": result, "first": 2, "after": after });
        let page = bots.post(RUNS, variables).await;
        let page = &page["data"]["botRuns"];
        let nodes = page["nodes"].as_array().expect("nodes");
        pages.push(nodes.iter().map(|node| node["id"].clone()).collect());
        assert!(pages.len() < 10, "the pages end");
        if page["pageInfo"]["hasNextPage"] != true {
            return pages;
        }
        after = page["pageInfo"]["endCursor"].clone();
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_296_each_result_and_the_active_run_come_newest_first(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = bot(&bots, "results").await;
    let ends = [
        ("succeeded", "completed"),
        ("failed", "timed_out"),
        ("stopped", "bot_stopped"),
        ("lost", "not_followed"),
        ("refused", "slots_full"),
        ("not_known", "not_recorded"),
    ];
    for (number, end) in (1..).zip(ends) {
        let minute = i32::try_from(number).unwrap();
        record(&pool, &bot, (number, minute), Some(end)).await;
    }
    record(&pool, &bot, (7, 7), None).await;

    let seen = nodes(&bots, json!({ "bot": bot })).await;
    let shown: Vec<Value> = (seen.iter())
        .map(|node| json!([node["id"], node["result"], node["reason"]]))
        .collect();
    let mut expected = vec![json!([run(7), null, null])];
    for (number, (result, reason)) in (1..).zip(ends).collect::<Vec<_>>().into_iter().rev() {
        expected.push(json!([
            run(number),
            result.to_uppercase(),
            reason.to_uppercase()
        ]));
    }
    assert_eq!(shown, expected);
    assert_eq!(seen[0]["endedAt"], Value::Null, "it is active");
    assert_eq!(seen[0]["startedAt"], "2030-05-05T00:07:00+00:00");
    assert_eq!(seen[1]["endedAt"], "2030-05-05T00:07:30+00:00");
    for (result, _) in ends {
        let result = result.to_uppercase();
        let only = nodes(&bots, json!({ "bot": bot, "result": result })).await;
        assert_eq!(only.len(), 1, "{result}");
        assert_eq!(only[0]["result"], json!(result));
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_296_pages_across_one_start_time_have_no_gap_and_no_repeat(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = bot(&bots, "paged").await;
    for number in 1..=5 {
        let end = if number % 2 == 0 {
            ("failed", "step_failed")
        } else {
            ("succeeded", "completed")
        };
        record(&pool, &bot, (number, 10), Some(end)).await;
    }
    record(&pool, &bot, (6, 9), Some(("succeeded", "completed"))).await;

    let ids = |numbers: &[u32]| -> Vec<Value> { numbers.iter().map(|n| json!(run(*n))).collect() };
    let all = paged(&bots, &bot, None).await;
    assert_eq!(all, [ids(&[5, 4]), ids(&[3, 2]), ids(&[1, 6])]);
    let succeeded = paged(&bots, &bot, Some("SUCCEEDED")).await;
    assert_eq!(succeeded, [ids(&[5, 3]), ids(&[1, 6])]);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn thr_296_a_run_has_its_trigger_its_machine_and_null_when_the_trigger_is_gone(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = bot(&bots, "linked").await;
    record(&pool, &bot, (1, 1), Some(("succeeded", "completed"))).await;
    record(&pool, &bot, (2, 2), Some(("refused", "node_refused"))).await;
    let trigger: String = sqlx::query_scalar(
        "INSERT INTO bots.triggers (id, bot_id, kind, reference, repository_id, author, \
         author_login, at, outcome) VALUES (gen_random_uuid(), $1::uuid, 'mention', 'issue#3', \
         $2::uuid, 501, 'octocat', timestamptz '2030-05-05 00:00Z', 'started') RETURNING id::text",
    )
    .bind(&bot)
    .bind(REPOSITORY)
    .fetch_one(&pool)
    .await
    .unwrap();
    sqlx::query("UPDATE bots.runs SET trigger_id = $1::uuid, device_id = $2::uuid, thread = NULL")
        .bind(&trigger)
        .bind(DEVICE)
        .execute(&pool)
        .await
        .unwrap();

    let seen = nodes(&bots, json!({ "bot": bot })).await;
    let expected = json!({ "id": trigger, "kind": "MENTION", "reference": "issue#3",
        "repositoryId": REPOSITORY, "author": "501", "authorLogin": "octocat",
        "at": "2030-05-05T00:00:00+00:00", "outcome": "STARTED", "reason": null, "thread": null });
    assert_eq!(seen.len(), 2);
    for node in &seen {
        assert_eq!(node["trigger"], expected, "two runs can have one trigger");
        assert_eq!(
            (&node["deviceId"], &node["bot"]),
            (&json!(DEVICE), &json!(bot))
        );
        assert_eq!(node["thread"], Value::Null);
    }

    sqlx::query("DELETE FROM bots.triggers")
        .execute(&pool)
        .await
        .unwrap();
    let kept = nodes(&bots, json!({ "bot": bot })).await;
    assert_eq!(kept.len(), 2);
    assert!(
        kept.iter().all(|node| node["trigger"].is_null()),
        "{kept:?}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_296_a_bot_shows_its_own_runs_only_and_an_unknown_bot_is_not_found(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let (mine, other) = (bot(&bots, "mine").await, bot(&bots, "other").await);
    record(&pool, &mine, (1, 1), Some(("succeeded", "completed"))).await;
    record(&pool, &other, (2, 2), None).await;

    let seen = nodes(&bots, json!({ "bot": mine })).await;
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0]["id"], run(1));
    // A cursor of the other bot moves the place in the list, never the bot.
    let after = format!("2030-05-05T00:02:00+00:00/{}", run(2));
    let seen = nodes(&bots, json!({ "bot": mine, "after": after })).await;
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0]["bot"], mine);
    let unknown = bots.post(RUNS, json!({ "bot": PROJECT })).await;
    assert_eq!(code(&unknown), "NOT_FOUND", "{unknown}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_296_a_wrong_size_cursor_or_id_is_refused(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = bot(&bots, "sizes").await;
    for wrong in [
        json!({ "bot": bot, "first": 0 }),
        json!({ "bot": bot, "first": 101 }),
        json!({ "bot": bot, "first": -1 }),
        json!({ "bot": bot, "after": "next" }),
        json!({ "bot": bot, "after": "2030-05-05T00:00:00Z/x' OR true" }),
        json!({ "bot": "nightly" }),
    ] {
        let refused = bots.post(RUNS, wrong.clone()).await;
        assert_eq!(code(&refused), "VALIDATION", "{wrong}: {refused}");
    }
    for right in [1, 100] {
        let empty = nodes(&bots, json!({ "bot": bot, "first": right })).await;
        assert_eq!(empty, Vec::<Value>::new());
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_296_a_read_key_reads_the_runs_and_nobody_without_a_token_does(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = bot(&bots, "reader").await;
    record(&pool, &bot, (1, 1), None).await;
    let key = bots.key("READ").await;
    let read = bots.hub.post(Some(&key), RUNS, json!({ "bot": bot })).await;
    assert_eq!(read["data"]["botRuns"]["nodes"][0]["id"], run(1), "{read}");
    let anonymous = bots.hub.post(None, RUNS, json!({ "bot": bot })).await;
    assert_eq!(code(&anonymous), "UNAUTHENTICATED", "{anonymous}");
}

/// A result that does not belong to its reason cannot come from this hub: the read fails and names
/// no stored word.
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn thr_296_a_record_that_the_hub_cannot_read_is_an_error(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let bot = bot(&bots, "unreadable").await;
    record(&pool, &bot, (1, 1), Some(("lost", "completed"))).await;
    let refused = bots.post(RUNS, json!({ "bot": bot })).await;
    assert_eq!(code(&refused), "INTERNAL", "{refused}");
    assert!(!refused.to_string().contains("completed"), "{refused}");
}
