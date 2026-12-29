//! The facts of a piece from GitHub itself, through the App of the hub: the loopback GitHub of the
//! projects (WKS-004, WKS-006; K-E1 Section 13).

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    bots::code,
    projects::forge::{Forge, forge, issue, pull, pull_as_issue, reply},
};

/// A workstream on the project of `octo/widgets` with one piece in it: both IDs.
async fn with_piece(forge: &Forge) -> (Value, Value) {
    let project = forge.kit.project("widgets").await["id"].clone();
    let made = forge.kit.post(
        "mutation($input: WorkstreamInput!) { makeWorkstream(input: $input) { id } }",
        json!({ "input": { "name": "Widgets", "level": "WORK", "projectIds": [project],
            "brief": { "purpose": "Ship." } } }),
    );
    let made = made.await;
    let id = made["data"]["makeWorkstream"]["id"].clone();
    assert!(id.is_string(), "{made}");
    let added = forge.kit.post(
        "mutation($id: ID!, $request: ID!, $input: WorkstreamPieceInput!) { \
         addWorkstreamPiece(workstream: $id, request: $request, input: $input) { id } }",
        json!({ "id": id, "request": Uuid::now_v7(),
            "input": { "title": "Move", "repositoryId": forge.repository } }),
    );
    let added = added.await;
    let piece = added["data"]["addWorkstreamPiece"]["id"].clone();
    assert!(piece.is_string(), "{added}");
    (id, piece)
}

async fn link(forge: &Forge, piece: &Value, link: Value) -> Value {
    let query = "mutation($id: ID!, $link: WorkstreamLinkInput!) { \
        linkWorkstreamPiece(id: $id, link: $link) { state wait mergedSha issueNumber } }";
    let variables = json!({ "id": piece, "link": link });
    forge.kit.post(query, variables).await
}

async fn state(forge: &Forge, id: &Value) -> Value {
    let query = "query($id: ID!) { workstream(id: $id) { pieces { state wait mergedSha } } }";
    let read = forge.kit.post(query, json!({ "id": id })).await;
    read["data"]["workstream"]["pieces"][0].clone()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_006_a_piece_follows_its_pull_request_on_github(pool: PgPool) {
    let forge = forge(&pool).await;
    let (id, piece) = with_piece(&forge).await;
    let mut seven = pull(7, "open");
    seven["mergeable_state"] = json!("blocked");
    forge.ok("/pulls/7", &seven);
    let linked = link(&forge, &piece, json!({ "pullRequestNumber": 7 })).await;
    let shown = &linked["data"]["linkWorkstreamPiece"];
    assert_eq!(shown["state"], "IN_REVIEW", "{linked}");

    seven["mergeable_state"] = json!("clean");
    forge.ok("/pulls/7", &seven);
    forge.clock.advance(60);
    let waits = json!({ "state": "WAITS_FOR_YOU", "wait": "MERGE", "mergedSha": null });
    assert_eq!(state(&forge, &id).await, waits);

    forge.reply("/pulls/7", reply(404, &[], "{}"));
    forge.clock.advance(60);
    assert_eq!(state(&forge, &id).await, waits, "the last fact");

    seven["state"] = json!("closed");
    seven["merged_at"] = json!("2030-05-03T10:00:00Z");
    seven["merge_commit_sha"] = json!("C".repeat(40));
    forge.ok("/pulls/7", &seven);
    forge.clock.advance(60);
    let done = json!({ "state": "DONE", "wait": null, "mergedSha": "c".repeat(40) });
    assert_eq!(state(&forge, &id).await, done);
    let asked = forge.heard("/pulls/7").len();
    assert_eq!(state(&forge, &id).await, done);
    assert_eq!(
        forge.heard("/pulls/7").len(),
        asked,
        "a merge is not read again"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_034_a_pull_request_that_was_sent_to_a_scratch_branch_is_not_done(pool: PgPool) {
    let forge = forge(&pool).await;
    let (id, piece) = with_piece(&forge).await;
    let mut seven = pull(7, "open");
    // GitHub fills this field of an open pull request with the commit of a test.
    seven["merge_commit_sha"] = json!("b".repeat(40));
    forge.ok("/pulls/7", &seven);
    link(&forge, &piece, json!({ "pullRequestNumber": 7 })).await;
    seven["base"]["ref"] = json!("scratch");
    seven["state"] = json!("closed");
    seven["merged_at"] = json!("2030-05-03T10:00:00Z");
    forge.ok("/pulls/7", &seven);
    forge.clock.advance(60);
    let open = json!({ "state": "ACCEPTED", "wait": null, "mergedSha": null });
    assert_eq!(state(&forge, &id).await, open);

    let mut eight = pull(8, "closed");
    eight["merged_at"] = json!("2030-05-03T10:00:00Z");
    eight["merge_commit_sha"] = json!("not a commit");
    forge.ok("/pulls/8", &eight);
    let linked = link(&forge, &piece, json!({ "pullRequestNumber": 8 })).await;
    let shown = &linked["data"]["linkWorkstreamPiece"];
    assert_eq!(shown["state"], "DONE", "{linked}");
    assert_eq!(shown["mergedSha"], Value::Null, "no commit is made up");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_004_a_pull_request_is_not_an_issue(pool: PgPool) {
    let forge = forge(&pool).await;
    let (_, piece) = with_piece(&forge).await;
    forge.ok("/issues/3", &issue(3));
    forge.ok("/issues/7", &pull_as_issue(7));
    let linked = link(&forge, &piece, json!({ "issueNumber": 3 })).await;
    let shown = &linked["data"]["linkWorkstreamPiece"];
    assert_eq!(shown["issueNumber"], 3, "{linked}");
    let refused = link(&forge, &piece, json!({ "issueNumber": 7 })).await;
    assert_eq!(code(&refused), "NOT_FOUND");
}
