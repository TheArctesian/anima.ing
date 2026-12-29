//! The record of a workstream: its defaults, its rules, its revisions and its end (WKS-001,
//! WKS-002, WKS-018, WKS-020, WKS-032, WKS-034).

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{DELETE, PROJECT, REPOSITORY, Streams, code, full_auto, input, refused_fields};
use crate::bots::{OTHER_PROJECT, OTHER_REPOSITORY};

const NOBODY: &str = "0190b000-0000-7000-8000-0000000000ff";

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_001_a_workstream_keeps_what_the_person_wrote(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let bot = streams.bots.make("lead", "Lead.").await["id"].clone();
    let mut wanted = full_auto("Billing");
    wanted["leadBotId"] = bot.clone();
    wanted["projectIds"] = json!([OTHER_PROJECT, PROJECT]);
    let made = streams.made(wanted).await;
    assert_eq!(made["revision"], 1);
    assert_eq!(made["state"], "ACTIVE");
    assert_eq!(made["level"], "FULL_AUTO", "the default level");
    assert_eq!(made["atOnce"], 4);
    assert_eq!(made["review"], true);
    assert_eq!(made["mergesOwnChecks"], false);
    assert_eq!(made["readsEveryone"], false);
    assert_eq!(made["leadBotId"], bot);
    assert_eq!(made["projectIds"], json!([OTHER_PROJECT, PROJECT]));
    let merge = json!([{ "repositoryId": REPOSITORY, "branch": "dev", "method": "SQUASH",
        "ownProcedure": false, "broken": false }]);
    assert_eq!(made["merges"], merge);
    assert_eq!(streams.get(&made["id"]).await, made);

    let deleted = streams.post(
        "mutation($id: ID!) { deleteBot(id: $id, confirm: \"lead\") }",
        json!({ "id": bot }),
    );
    assert!(deleted.await["errors"].is_null());
    let after = streams.get(&made["id"]).await;
    assert_eq!(after["leadBotId"], Value::Null, "no lead without its bot");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_034_full_auto_needs_a_branch_and_the_word_of_the_person_each_time(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let mut quiet = full_auto("Billing");
    quiet["confirmed"] = json!(false);
    let refused = streams.make(quiet.clone()).await;
    assert_eq!(refused_fields(&refused), ["confirmed"]);
    let mut nowhere = full_auto("Billing");
    nowhere["merges"] = json!([]);
    let refused = streams.make(nowhere).await;
    assert_eq!(refused_fields(&refused), ["merges"]);

    let id = streams.made(input("Billing")).await["id"].clone();
    let raised = streams.change(&id, 1, quiet).await;
    assert_eq!(refused_fields(&raised), ["confirmed"]);
    assert_eq!(streams.get(&id).await["level"], "WORK");
    let raised = streams.change(&id, 1, full_auto("Billing")).await;
    assert_eq!(raised["data"]["changeWorkstream"]["level"], "FULL_AUTO");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_001_what_a_workstream_names_must_exist(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let with = |field: &str, value: Value| {
        let mut input = full_auto("Billing");
        input[field] = value;
        input
    };
    let merge = |repository: &str| json!([{ "repositoryId": repository, "branch": "dev", "method": "MERGE" }]);
    for unknown in [
        with("projectIds", json!([PROJECT, NOBODY])),
        with("leadBotId", json!(NOBODY)),
        with("merges", merge(NOBODY)),
    ] {
        let refused = streams.make(unknown).await;
        assert_eq!(code(&refused), "NOT_FOUND", "{refused}");
    }
    let foreign = streams.make(with("merges", merge(OTHER_REPOSITORY))).await;
    assert_eq!(refused_fields(&foreign), ["merges.repositoryId"]);
    let list = streams.post("{ workstreams { id } }", json!({})).await;
    assert_eq!(list["data"]["workstreams"], json!([]));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_002_an_old_revision_changes_nothing(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let changed = streams.change(&id, 1, input("Invoices")).await;
    assert_eq!(changed["data"]["changeWorkstream"]["revision"], 2);

    let stale = streams.change(&id, 1, input("Late")).await;
    assert_eq!(code(&stale), "CONFLICT");
    let set = |revision: i32, state: &'static str| {
        let query = "mutation($id: ID!, $revision: Int!, $state: WorkstreamState!) { \
            setWorkstreamState(id: $id, revision: $revision, state: $state) { state revision } }";
        streams.post(
            query,
            json!({ "id": id, "revision": revision, "state": state }),
        )
    };
    assert_eq!(code(&set(1, "PAUSED").await), "CONFLICT");
    let paused = set(2, "PAUSED").await;
    let now = json!({ "state": "PAUSED", "revision": 3 });
    assert_eq!(paused["data"]["setWorkstreamState"], now, "{paused}");
    let now = streams.get(&id).await;
    assert_eq!(now["name"], "Invoices");
    assert_eq!(
        streams.actions().await,
        ["workstream.make", "workstream.change", "workstream.state"]
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_002_a_secret_in_the_brief_is_refused_and_not_repeated(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let mut leaky = input("Billing");
    leaky["brief"]["notPartOfIt"] = json!("The database.\npassword=hunter2-hunter2");
    let refused = streams.make(leaky.clone()).await;
    assert_eq!(refused_fields(&refused), ["brief.notPartOfIt"]);
    assert!(!refused.to_string().contains("hunter2"), "{refused}");
    let id = streams.made(input("Billing")).await["id"].clone();
    let refused = streams.change(&id, 1, leaky).await;
    assert_eq!(refused_fields(&refused), ["brief.notPartOfIt"]);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_001_a_deletion_takes_the_record_and_leaves_the_threads(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    streams.question(&id, &piece).await;
    let thread = streams.thread("working").await;
    streams.link(&piece, json!({ "threadId": thread })).await;

    let delete = |confirm: &str| streams.post(DELETE, json!({ "id": id, "confirm": confirm }));
    assert_eq!(refused_fields(&delete("billing").await), ["confirm"]);
    for busy in ["starting", "working", "needs_you"] {
        streams.thread_is(thread, busy).await;
        assert_eq!(code(&delete("Billing").await), "CONFLICT", "{busy}");
    }
    streams.thread_is(thread, "idle").await;
    let deleted = delete("Billing").await;
    assert_eq!(deleted["data"]["deleteWorkstream"], id, "{deleted}");

    assert_eq!(streams.get(&id).await, Value::Null);
    let left: i64 = sqlx::query_scalar(
        "SELECT (SELECT count(*) FROM workstreams.projects) \
         + (SELECT count(*) FROM workstreams.pieces) \
         + (SELECT count(*) FROM workstreams.piece_threads) \
         + (SELECT count(*) FROM workstreams.decisions) \
         + (SELECT count(*) FROM workstreams.decision_pieces)",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(left, 0);
    let threads: i64 = sqlx::query_scalar("SELECT count(*) FROM agent_threads.summaries")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(threads, 1);
    assert_eq!(code(&delete("Billing").await), "NOT_FOUND");
}
