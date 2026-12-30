//! The state of a piece comes from its threads and from GitHub, never from words (WKS-006,
//! WKS-007, WKS-031).

use anima_hub::work::workstreams::model::{Merged, Seen};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{Streams, full_auto, input, merged, merged_into_default};

/// The first piece as `workstream` shows it: its state, wait, notes and merge.
async fn row(streams: &Streams, id: &Value) -> Value {
    let piece = streams.get(id).await["pieces"][0].clone();
    json!([
        piece["state"],
        piece["wait"],
        piece["notes"],
        piece["mergedSha"]
    ])
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_006_the_state_follows_the_threads(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    assert_eq!(
        row(&streams, &id).await,
        json!(["ACCEPTED", null, [], null])
    );
    let thread = streams.thread("working").await;
    streams.link(&piece, json!({ "threadId": thread })).await;
    for (state, shown) in [
        ("starting", json!(["WORKING", null, [], null])),
        ("working", json!(["WORKING", null, [], null])),
        ("needs_you", json!(["WAITS_FOR_YOU", "QUESTION", [], null])),
        ("idle", json!(["ACCEPTED", null, ["NOTHING_TO_SHOW"], null])),
        (
            "stopped",
            json!(["ACCEPTED", null, ["NOTHING_TO_SHOW"], null]),
        ),
    ] {
        streams.thread_is(thread, state).await;
        assert_eq!(row(&streams, &id).await, shown, "{state}");
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_006_the_state_follows_the_pull_request(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    streams.github.pull(7, Seen::Open { ready: false });
    let linked = streams
        .link(&piece, json!({ "pullRequestNumber": 7 }))
        .await;
    assert_eq!(
        linked["data"]["linkWorkstreamPiece"]["state"], "IN_REVIEW",
        "{linked}"
    );
    streams.github.pull(7, Seen::Open { ready: true });
    let waits = json!(["WAITS_FOR_YOU", "MERGE", [], null]);
    assert_eq!(row(&streams, &id).await, waits);
    streams.github.pull(7, Seen::Closed);
    assert_eq!(
        row(&streams, &id).await,
        json!(["ACCEPTED", null, [], null])
    );
    let commit = "a".repeat(40);
    streams.github.pull(7, merged_into_default());
    let done = json!(["DONE", null, [], commit]);
    assert_eq!(row(&streams, &id).await, done);
    // The hub saw the merge: nothing that GitHub says later takes it back.
    streams.github.pull(7, Seen::Open { ready: false });
    assert_eq!(row(&streams, &id).await, done);
    streams.github.down(true);
    assert_eq!(row(&streams, &id).await, done);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_006_an_unreadable_github_keeps_the_last_fact_and_shows_no_merge(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    streams.github.pull(7, Seen::Open { ready: false });
    streams
        .link(&piece, json!({ "pullRequestNumber": 7 }))
        .await;
    streams.github.pull(7, Seen::Open { ready: true });
    let waits = json!(["WAITS_FOR_YOU", "MERGE", [], null]);
    assert_eq!(row(&streams, &id).await, waits);

    streams.github.down(true);
    streams.github.pull(7, merged_into_default());
    assert_eq!(row(&streams, &id).await, waits, "the last fact");
    streams.github.down(false);
    assert_eq!(row(&streams, &id).await[0], "DONE");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_034_only_a_merge_into_the_right_branch_finishes_a_piece(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(full_auto("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    let thread = streams.thread("stopped").await;
    streams.link(&piece, json!({ "threadId": thread })).await;
    streams.github.pull(7, Seen::Open { ready: false });
    streams
        .link(&piece, json!({ "pullRequestNumber": 7 }))
        .await;
    // Its agent sends it to a different branch, and it is merged there.
    streams.github.pull(7, merged("scratch"));
    let open = json!(["ACCEPTED", null, [], null]);
    assert_eq!(row(&streams, &id).await, open);

    // `merges` has a branch for the repository, so its default branch does not count.
    let second = streams.piece(&id, "Second").await;
    streams.github.pull(8, merged_into_default());
    let linked = streams
        .link(&second, json!({ "pullRequestNumber": 8 }))
        .await;
    let state = &linked["data"]["linkWorkstreamPiece"]["state"];
    assert_eq!(*state, "ACCEPTED", "{linked}");
    let third = streams.piece(&id, "Third").await;
    streams.github.pull(9, merged("dev"));
    let linked = streams
        .link(&third, json!({ "pullRequestNumber": 9 }))
        .await;
    assert_eq!(linked["data"]["linkWorkstreamPiece"]["state"], "DONE");

    // The person permits the branch: the merge into it counts, and nothing takes a finish back.
    let mut wider = full_auto("Billing");
    wider["merges"][0]["branch"] = json!("scratch");
    let changed = streams.change(&id, 1, wider).await;
    let pieces = &changed["data"]["changeWorkstream"]["pieces"];
    let states: Vec<&Value> = (0..3).map(|at| &pieces[at]["state"]).collect();
    assert_eq!(states, ["DONE", "ACCEPTED", "DONE"], "{changed}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_006_a_merge_with_no_commit_finishes_and_shows_none(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    let bare = Merged {
        base: "main".to_owned(),
        into_default: true,
        commit: None,
    };
    streams.github.pull(7, Seen::Merged(bare));
    streams
        .link(&piece, json!({ "pullRequestNumber": 7 }))
        .await;
    assert_eq!(row(&streams, &id).await, json!(["DONE", null, [], null]));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_006_a_piece_past_the_budget_is_read_by_a_later_query(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    for number in 1..=5 {
        let piece = streams.piece(&id, "Move").await;
        streams.github.pull(number, Seen::Open { ready: false });
        let link = json!({ "pullRequestNumber": number });
        streams.link(&piece, link).await;
    }
    let before = streams.get(&id).await;
    streams.github.read.lock().unwrap().clear();
    let mut read = Vec::new();
    for _ in 0..3 {
        streams.clock.advance(60);
        *streams.github.budget.lock().unwrap() = Some(2);
        assert_eq!(streams.get(&id).await, before, "nothing changed");
        let mut now = std::mem::take(&mut *streams.github.read.lock().unwrap());
        now.sort_unstable();
        read.push(now);
    }
    assert_eq!(read, [vec![1, 2], vec![3, 4], vec![1, 5]]);
    let moved: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM workstreams.pieces WHERE changed_at <> created_at",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(moved, 0, "a read with no new fact is no change");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_006_what_is_dropped_or_finished_is_not_read(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let mut pieces = Vec::new();
    for number in 1..=3 {
        let piece = streams.piece(&id, "Move").await;
        streams.github.pull(number, Seen::Open { ready: false });
        let link = json!({ "pullRequestNumber": number });
        streams.link(&piece, link).await;
        pieces.push(piece);
    }
    let read = || std::mem::take(&mut *streams.github.read.lock().unwrap());
    streams.decide(&pieces[0], "DROP").await;
    streams.decide(&pieces[1], "DONE").await;
    read();
    streams.get(&id).await;
    assert_eq!(read(), [3]);
    let finish = "mutation($id: ID!) { \
        setWorkstreamState(id: $id, revision: 1, state: FINISHED) { state } }";
    streams.post(finish, json!({ "id": id })).await;
    streams.get(&id).await;
    assert_eq!(read(), [] as [i32; 0]);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_007_the_title_of_a_thread_never_finishes_a_piece(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    let thread = streams.thread("stopped").await;
    sqlx::query("UPDATE agent_threads.summaries SET title = 'Done, merged and finished'")
        .execute(&pool)
        .await
        .unwrap();
    streams.link(&piece, json!({ "threadId": thread })).await;
    let shown = row(&streams, &id).await;
    assert_eq!(shown, json!(["ACCEPTED", null, ["NOTHING_TO_SHOW"], null]));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_006_a_ready_pull_request_waits_for_the_person_only_below_full_auto(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(full_auto("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    streams.github.pull(7, Seen::Open { ready: true });
    streams
        .link(&piece, json!({ "pullRequestNumber": 7 }))
        .await;
    let shown = row(&streams, &id).await;
    assert_eq!(shown, json!(["IN_REVIEW", null, [], null]));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_001_the_list_starts_with_what_waits_for_the_person(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let names = || async {
        let list = streams.post("{ workstreams { name } }", json!({})).await;
        let rows = list["data"]["workstreams"].as_array().unwrap().clone();
        let names = rows
            .iter()
            .map(|row| row["name"].as_str().unwrap().to_owned());
        names.collect::<Vec<_>>()
    };
    let old = streams.made(input("Old")).await["id"].clone();
    sqlx::query("UPDATE workstreams.workstreams SET changed_at = changed_at - interval '1 day'")
        .execute(&pool)
        .await
        .unwrap();
    streams.made(input("New")).await;
    assert_eq!(names().await, ["New", "Old"]);
    let piece = streams.piece(&old, "Move").await;
    let thread = streams.thread("needs_you").await;
    streams.link(&piece, json!({ "threadId": thread })).await;
    assert_eq!(names().await, ["Old", "New"]);
}
