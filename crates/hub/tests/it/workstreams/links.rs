//! One pull request is of one piece, the limits of a workstream, and what is written while GitHub is
//! read (WKS-004, WKS-006).

use anima_hub::work::workstreams::model::Seen;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{Streams, code, input, merged_into_default, refused_fields};

fn pull(number: i32) -> Value {
    json!({ "pullRequestNumber": number })
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_004_a_pull_request_belongs_to_one_piece(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let other = streams.made(input("Other")).await["id"].clone();
    streams.github.pull(7, Seen::Open { ready: false });
    streams.github.pull(8, Seen::Open { ready: false });
    let first = streams.piece(&id, "First").await;
    let foreign = streams.piece(&other, "Foreign").await;
    assert!(streams.link(&first, pull(7)).await["errors"].is_null());
    assert_eq!(code(&streams.link(&foreign, pull(7)).await), "CONFLICT");
    let again = streams.link(&first, pull(7)).await;
    assert!(again["errors"].is_null(), "the same piece: {again}");
    streams.link(&first, pull(8)).await;
    let free = streams.link(&foreign, pull(7)).await;
    assert!(free["errors"].is_null(), "{free}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_004_two_pieces_that_ask_at_one_time_do_not_share_a_pull_request(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let other = streams.made(input("Other")).await["id"].clone();
    streams.github.pull(7, Seen::Open { ready: false });
    let first = streams.piece(&id, "First").await;
    let second = streams.piece(&other, "Second").await;
    let (a, b) = tokio::join!(
        streams.link(&first, pull(7)),
        streams.link(&second, pull(7))
    );
    let refused: Vec<&Value> = [&a, &b]
        .into_iter()
        .filter(|answer| !answer["errors"].is_null())
        .collect();
    assert_eq!(refused.len(), 1, "{a} {b}");
    assert_eq!(code(refused[0]), "CONFLICT");
    let held: i64 =
        sqlx::query_scalar("SELECT count(*) FROM workstreams.pieces WHERE pull_request_number = 7")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(held, 1);
}

/// Runs `meanwhile` after GitHub answered a query about `number` and before the hub stores it.
async fn while_reading<T>(
    streams: &Streams,
    (id, number): (&Value, i32),
    meanwhile: impl Future<Output = T>,
) {
    let held = streams.github.hold(number);
    tokio::join!(streams.get(id), async {
        held.reached.notified().await;
        meanwhile.await;
        held.go.notify_one();
    });
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_006_an_old_answer_overwrites_no_merge_and_no_link(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    let stored = || async {
        let row: (Option<i32>, Option<String>) = sqlx::query_as(
            "SELECT pull_request_number, pull_request_state FROM workstreams.pieces",
        )
        .fetch_one(&pool)
        .await
        .unwrap();
        row
    };
    let is = |number: i32, state: &str| (Some(number), Some(state.to_owned()));
    for number in [7, 8, 9] {
        streams.github.pull(number, Seen::Open { ready: false });
    }
    streams.link(&piece, pull(7)).await;

    // A query has the answer "ready" for 7, and the person links 8.
    streams.github.pull(7, Seen::Open { ready: true });
    while_reading(&streams, (&id, 7), streams.link(&piece, pull(8))).await;
    assert_eq!(stored().await, is(8, "open"), "the new link");

    // The person links 9 and then 8 again: the number is the same, and the answer is old.
    streams.github.pull(8, Seen::Closed);
    while_reading(&streams, (&id, 8), async {
        streams.link(&piece, pull(9)).await;
        streams.github.pull(8, Seen::Open { ready: true });
        streams.link(&piece, pull(8)).await;
    })
    .await;
    assert_eq!(stored().await, is(8, "ready"), "the link that came back");

    // A query has "closed", and a different query sees the merge.
    streams.github.pull(8, Seen::Closed);
    while_reading(&streams, (&id, 8), async {
        streams.github.pull(8, merged_into_default());
        streams.get(&id).await;
    })
    .await;
    assert_eq!(stored().await, is(8, "merged"), "the merge");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_006_a_link_with_an_old_answer_keeps_the_merge_that_the_hub_saw(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    streams.github.pull(7, Seen::Open { ready: false });
    streams.link(&piece, pull(7)).await;
    let held = streams.github.hold(7);
    let (linked, ()) = tokio::join!(streams.link(&piece, pull(7)), async {
        held.reached.notified().await;
        streams.github.pull(7, merged_into_default());
        assert_eq!(streams.get(&id).await["pieces"][0]["state"], "DONE");
        held.go.notify_one();
    });
    assert_eq!(
        linked["data"]["linkWorkstreamPiece"]["state"], "DONE",
        "{linked}"
    );
    // GitHub's last good answer can be older than the merge.
    streams.github.pull(7, Seen::Open { ready: false });
    let linked = streams.link(&piece, pull(7)).await;
    assert_eq!(
        linked["data"]["linkWorkstreamPiece"]["state"], "DONE",
        "{linked}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_004_a_workstream_has_500_pieces_and_a_piece_has_100_threads(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    let last = streams.thread("idle").await;
    streams.link(&piece, json!({ "threadId": last })).await;
    let fill = "INSERT INTO workstreams.piece_threads (piece_id, thread_id, linked_at) \
        SELECT $1::uuid, gen_random_uuid(), now() FROM generate_series(1, 99)";
    let made = sqlx::query(fill).bind(piece.as_str()).execute(&pool).await;
    assert_eq!(made.unwrap().rows_affected(), 99);
    let more = streams.thread("idle").await;
    let refused = streams.link(&piece, json!({ "threadId": more })).await;
    assert_eq!(refused_fields(&refused), ["link.threadId"]);
    let again = streams.link(&piece, json!({ "threadId": last })).await;
    assert!(again["errors"].is_null(), "a linked thread: {again}");

    let fill = "INSERT INTO workstreams.pieces (id, workstream_id, position, title, description, \
        finish_line, standing, created_at, changed_at) SELECT gen_random_uuid(), $1::uuid, n, 'x', \
        '', '', 'dropped', now(), now() FROM generate_series(2, 499) AS n";
    sqlx::query(fill)
        .bind(id.as_str())
        .execute(&pool)
        .await
        .unwrap();
    let request = Uuid::now_v7();
    let add = |request: Uuid| streams.add(&id, request, json!({ "title": "More" }));
    assert!(add(request).await["errors"].is_null(), "the 500th");
    assert_eq!(refused_fields(&add(Uuid::now_v7()).await), ["workstream"]);
    assert!(add(request).await["errors"].is_null(), "a repeat");
}
