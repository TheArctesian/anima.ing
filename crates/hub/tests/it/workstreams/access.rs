//! Only the person changes a workstream; any token reads one (WKS-030, R-981).

use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::{PROJECT, REPOSITORY, Streams, code, full_auto, input};

/// Each mutation with valid variables.
fn mutations(id: &Value, piece: &Value, question: Uuid) -> Vec<(&'static str, Value)> {
    vec![
        (
            "mutation($input: WorkstreamInput!) { makeWorkstream(input: $input) { id } }",
            json!({ "input": input("Second") }),
        ),
        (
            "mutation($id: ID!, $input: WorkstreamInput!) { \
             changeWorkstream(id: $id, revision: 1, input: $input) { id } }",
            json!({ "id": id, "input": input("Renamed") }),
        ),
        (
            "mutation($id: ID!) { setWorkstreamState(id: $id, revision: 1, state: PAUSED) { id } }",
            json!({ "id": id }),
        ),
        (
            "mutation($id: ID!, $request: ID!, $input: WorkstreamPieceInput!) { \
             addWorkstreamPiece(workstream: $id, request: $request, input: $input) { id } }",
            json!({ "id": id, "request": Uuid::now_v7(), "input": { "title": "Second" } }),
        ),
        (
            "mutation($id: ID!) { decideWorkstreamPiece(id: $id, decision: DONE) { id } }",
            json!({ "id": piece }),
        ),
        (
            "mutation($id: ID!, $pieces: [ID!]!) { \
             orderWorkstreamPieces(workstream: $id, revision: 1, pieces: $pieces) { id } }",
            json!({ "id": id, "pieces": [piece] }),
        ),
        (
            "mutation($id: ID!, $link: WorkstreamLinkInput!) { \
             linkWorkstreamPiece(id: $id, link: $link) { id } }",
            json!({ "id": piece, "link": { "threadId": Uuid::now_v7() } }),
        ),
        (
            "mutation($id: ID!) { \
             decideWorkstreamQuestion(id: $id, revision: 1, answer: \"Keep them\") { id } }",
            json!({ "id": question }),
        ),
        (
            "mutation($id: ID!, $request: ID!) { \
             tellWorkstreamLead(workstream: $id, request: $request, text: \"Do it\") { id } }",
            json!({ "id": id, "request": Uuid::now_v7() }),
        ),
        (
            "mutation($id: ID!) { stopWorkstream(id: $id) { workstream { id } } }",
            json!({ "id": id }),
        ),
        (
            "mutation($id: ID!) { deleteWorkstream(id: $id, confirm: \"First\") }",
            json!({ "id": id }),
        ),
    ]
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_030_no_key_and_no_declared_agent_changes_a_workstream(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("First")).await["id"].clone();
    let piece = streams.piece(&id, "Move").await;
    let question = streams.question(&id, &piece).await;
    let before = streams.get(&id).await;
    let written = streams.actions().await;
    let key = streams.bots.key("WRITE").await;
    for (query, variables) in mutations(&id, &piece, question) {
        let by_key = streams.bots.hub.post(Some(&key), query, variables.clone());
        assert_eq!(code(&by_key.await), "FORBIDDEN", "a key: {query}");
        let by_agent = streams.bots.as_agent(query, variables.clone()).await;
        assert_eq!(code(&by_agent), "FORBIDDEN", "an agent: {query}");
        let signed_out = streams.bots.hub.post(None, query, variables).await;
        assert_eq!(code(&signed_out), "UNAUTHENTICATED", "no token: {query}");
    }
    assert_eq!(streams.get(&id).await, before);
    assert_eq!(streams.actions().await, written);
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_030_a_read_key_reads_and_the_command_line_changes(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("First")).await["id"].clone();
    let key = streams.bots.key("READ").await;
    let query = "query($id: ID!) { workstreams { id } workstream(id: $id) { name } }";
    let read = streams
        .bots
        .hub
        .post(Some(&key), query, json!({ "id": id }));
    let read = read.await;
    assert_eq!(read["data"]["workstreams"][0]["id"], id, "{read}");
    assert_eq!(read["data"]["workstream"]["name"], "First");
    let agent = streams.bots.as_agent(query, json!({ "id": id })).await;
    assert_eq!(agent["data"]["workstream"]["name"], "First", "{agent}");

    let terminal = streams.bots.command_line().await;
    let made = streams.bots.hub.post(
        Some(&terminal),
        "mutation($input: WorkstreamInput!) { makeWorkstream(input: $input) { projectIds } }",
        json!({ "input": input("Second") }),
    );
    let made = made.await;
    let projects = &made["data"]["makeWorkstream"]["projectIds"];
    assert_eq!(*projects, json!([PROJECT]), "{made}");
}

/// The kind of actor and token of the newest entry, and what it says of the wide settings.
async fn newest(pool: &PgPool) -> Value {
    let (actor, token, change): (String, Option<String>, Value) = sqlx::query_as(
        "SELECT actor_kind, token_kind, change FROM events.audit_log \
         WHERE target_type = 'workstream' ORDER BY id DESC LIMIT 1",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    json!({ "actor": actor, "token": token, "level": change["level"], "merges": change["merges"],
        "mergesOwnChecks": change["mergesOwnChecks"], "readsEveryone": change["readsEveryone"],
        "review": change["review"], "changed": change["changed"] })
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn wks_020_the_entry_of_a_raise_holds_each_wide_setting_and_the_token(pool: PgPool) {
    let streams = Streams::new(&pool).await;
    let id = streams.made(input("First")).await["id"].clone();
    let narrow = newest(&pool).await;
    assert_eq!(narrow["level"], "work", "{narrow}");
    let mut wide = full_auto("First");
    wide["mergesOwnChecks"] = json!(true);
    wide["readsEveryone"] = json!(true);
    wide["review"] = json!(false);
    wide["merges"][0]["ownProcedure"] = json!(true);
    let terminal = streams.bots.command_line().await;
    let query = "mutation($id: ID!, $input: WorkstreamInput!) { \
        changeWorkstream(id: $id, revision: 1, input: $input) { level } }";
    let raised = json!({ "id": id, "input": wide });
    let raised = streams.bots.hub.post(Some(&terminal), query, raised).await;
    assert_eq!(
        raised["data"]["changeWorkstream"]["level"], "FULL_AUTO",
        "{raised}"
    );
    let merges = json!([{ "repositoryId": REPOSITORY, "branch": "dev", "method": "squash",
        "ownProcedure": true }]);
    let expected = json!({ "actor": "user", "token": "command_line", "level": "full_auto",
        "merges": merges, "mergesOwnChecks": true, "readsEveryone": true, "review": false,
        "changed": ["atOnce", "level", "merges", "mergesOwnChecks", "readsEveryone", "review"] });
    let entry = newest(&pool).await;
    assert_ne!(entry["token"], narrow["token"], "a different kind of token");
    assert_eq!(entry, expected);
}
