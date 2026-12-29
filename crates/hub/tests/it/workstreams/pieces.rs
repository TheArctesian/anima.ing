//! The pieces of a workstream: a repeated request, the order, the links and the word of the person
//! (WKS-004 to WKS-008).

use anima_hub::work::workstreams::model::Seen;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{REPOSITORY, Streams, code, input, merged_into_default, refused_fields};
use crate::bots::OTHER_REPOSITORY;

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_005_a_repeated_request_adds_one_piece(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let request = Uuid::now_v7();
    let first = streams.add(&id, request, json!({ "title": "Move" })).await;
    let piece = first["data"]["addWorkstreamPiece"].clone();
    assert_eq!(piece["state"], "ACCEPTED", "{first}");
    assert_eq!(piece["createdByLead"], false);
    let again = streams.add(&id, request, json!({ "title": "Move" })).await;
    assert_eq!(again["data"]["addWorkstreamPiece"], piece);
    assert_eq!(
        streams.actions().await,
        ["workstream.make", "workstream.piece.add"],
        "a repeat writes no second entry"
    );
    let other = streams.made(input("Other")).await["id"].clone();
    let taken = streams
        .add(&other, request, json!({ "title": "Move" }))
        .await;
    assert_eq!(code(&taken), "CONFLICT");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_005_two_requests_at_one_time_add_one_piece(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let request = Uuid::now_v7();
    let add = || streams.add(&id, request, json!({ "title": "Move" }));
    let (first, second) = tokio::join!(add(), add());
    assert_eq!(first, second);
    assert_eq!(first["data"]["addWorkstreamPiece"]["title"], "Move");
    let pieces = streams.get(&id).await["pieces"].clone();
    assert_eq!(pieces.as_array().map(Vec::len), Some(1));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_008_a_piece_waits_only_for_pieces_of_its_workstream(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let other = streams.made(input("Other")).await["id"].clone();
    let first = streams.piece(&id, "First").await;
    let foreign = streams.piece(&other, "Foreign").await;
    let add = |waits: Value| {
        let input = json!({ "title": "Second", "waitsFor": waits });
        streams.add(&id, Uuid::now_v7(), input)
    };
    let added = add(json!([first])).await;
    let waits = &added["data"]["addWorkstreamPiece"]["waitsFor"];
    assert_eq!(*waits, json!([first]), "{added}");
    assert_eq!(refused_fields(&add(json!([foreign])).await), ["waitsFor"]);
    let twice = add(json!([first, first])).await;
    assert_eq!(refused_fields(&twice), ["waitsFor"]);
    let outside = json!({ "title": "Second", "repositoryId": OTHER_REPOSITORY });
    let outside = streams.add(&id, Uuid::now_v7(), outside).await;
    assert_eq!(refused_fields(&outside), ["repositoryId"]);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_008_an_order_names_each_piece_one_time(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let (a, b) = (streams.piece(&id, "A").await, streams.piece(&id, "B").await);
    let order = |revision: i32, pieces: Value| {
        let query = "mutation($id: ID!, $revision: Int!, $pieces: [ID!]!) { \
            orderWorkstreamPieces(workstream: $id, revision: $revision, pieces: $pieces) { \
            revision pieces { title } } }";
        streams.post(
            query,
            json!({ "id": id, "revision": revision, "pieces": pieces }),
        )
    };
    for wrong in [json!([a]), json!([a, a]), json!([a, b, b]), json!([])] {
        let refused = order(1, wrong).await;
        assert_eq!(refused_fields(&refused), ["pieces"]);
    }
    let ordered = order(1, json!([b, a])).await;
    let now = json!({ "revision": 2, "pieces": [{ "title": "B" }, { "title": "A" }] });
    assert_eq!(ordered["data"]["orderWorkstreamPieces"], now, "{ordered}");
    assert_eq!(code(&order(1, json!([a, b])).await), "CONFLICT");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_006_the_person_drops_finishes_and_takes_a_piece_again(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    for (decision, state) in [
        ("DROP", "DROPPED"),
        ("DONE", "DONE"),
        ("ACCEPT", "ACCEPTED"),
    ] {
        let decided = streams.decide(&piece, decision).await;
        let now = &decided["data"]["decideWorkstreamPiece"]["state"];
        assert_eq!(*now, state, "{decided}");
    }
}

/// A wrong link does not stay: each merge is one of a person until the hub merges (WK10).
#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_004_the_person_corrects_a_wrong_link_after_a_merge(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    let link = |number: i32| streams.link(&piece, json!({ "pullRequestNumber": number }));
    let shown = |answer: Value, field: &str| {
        let piece = &answer["data"][field];
        json!([
            piece["state"],
            piece["mergedSha"],
            piece["pullRequestNumber"]
        ])
    };
    streams.github.pull(7, merged_into_default());
    streams.github.pull(8, Seen::Open { ready: false });
    let commit = "a".repeat(40);
    let done = json!(["DONE", commit, 7]);
    assert_eq!(shown(link(7).await, "linkWorkstreamPiece"), done);
    for (decision, state) in [("DROP", "DROPPED"), ("DONE", "DONE"), ("ACCEPT", "DONE")] {
        let decided = shown(
            streams.decide(&piece, decision).await,
            "decideWorkstreamPiece",
        );
        assert_eq!(decided, json!([state, commit, 7]), "{decision}");
    }
    let now = json!(["IN_REVIEW", null, 8]);
    assert_eq!(shown(link(8).await, "linkWorkstreamPiece"), now);
    assert_eq!(streams.get(&id).await["pieces"][0]["state"], "IN_REVIEW");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_004_only_a_thing_that_exists_is_linked(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("Billing")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    streams.github.issues.lock().unwrap().push(3);
    let linked = streams.link(&piece, json!({ "issueNumber": 3 })).await;
    let shown = &linked["data"]["linkWorkstreamPiece"];
    assert_eq!(shown["issueNumber"], 3, "{linked}");
    assert_eq!(shown["repositoryId"], REPOSITORY);
    for missing in [
        json!({ "issueNumber": 4 }),
        json!({ "pullRequestNumber": 4 }),
        json!({ "threadId": Uuid::now_v7() }),
    ] {
        let refused = streams.link(&piece, missing).await;
        assert_eq!(code(&refused), "NOT_FOUND", "{refused}");
    }
    let both = json!({ "issueNumber": 3, "pullRequestNumber": 4 });
    assert_eq!(refused_fields(&streams.link(&piece, both).await), ["link"]);
    let none = streams.link(&piece, json!({})).await;
    assert_eq!(refused_fields(&none), ["link"]);
    let zero = streams.link(&piece, json!({ "issueNumber": 0 })).await;
    assert_eq!(refused_fields(&zero), ["link.issueNumber"]);

    let bare = streams.add(&id, Uuid::now_v7(), json!({ "title": "Bare" }));
    let bare = bare.await["data"]["addWorkstreamPiece"]["id"].clone();
    let refused = streams.link(&bare, json!({ "issueNumber": 3 })).await;
    assert_eq!(refused_fields(&refused), ["link.issueNumber"]);
    streams.github.down(true);
    let unread = streams.link(&piece, json!({ "issueNumber": 3 })).await;
    assert_eq!(code(&unread), "UNAVAILABLE");
}
