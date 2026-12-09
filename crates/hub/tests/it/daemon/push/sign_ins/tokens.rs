//! Who may ask for a copy (R-771, decision 3): the token of the command line may use
//! `copyAgentSignInToHub` and `agentSignInSources`, as the approved contract says, and is still
//! refused on `setBotAskers`, `hubAgentSignIns` and `removeHubAgentSignIn`. An API key and a
//! request that declares an AI agent are refused on all of them.

use axum::{
    body::Body,
    http::{Request, header},
};
use serde_json::{Value, json};
use sqlx::PgPool;

use super::{COPY, SOURCES, code, message};
use crate::daemon::harness::{Daemons, PERMITTED, PVE_01, api_key, pushing_now};

const ASKERS: &str =
    "mutation($id: ID!) { setBotAskers(id: $id, revision: 1, accounts: []) { id } }";
const HUB_COPIES: &str = "{ hubAgentSignIns { program } }";
const REMOVE: &str = "mutation { removeHubAgentSignIn(program: codex) }";

fn copy_of_pve() -> Value {
    json!({ "program": "codex", "device": PVE_01 })
}

async fn command_line(daemons: &Daemons) -> String {
    let query = "mutation($c: String!) { issueCommandLineToken(computer: $c) { token } }";
    let issued = daemons.operate(query, json!({ "c": "studio" })).await;
    issued["data"]["issueCommandLineToken"]["token"]
        .as_str()
        .unwrap_or_else(|| panic!("no token: {issued}"))
        .to_owned()
}

async fn as_agent(daemons: &Daemons, query: &str, variables: Value) -> Value {
    let body = json!({ "query": query, "variables": variables }).to_string();
    let request = Request::post("/graphql")
        .header(header::CONTENT_TYPE, "application/json")
        .header(
            header::AUTHORIZATION,
            format!("Bearer {}", daemons.operator),
        )
        .header("anima-actor", "agent")
        .body(Body::from(body))
        .unwrap();
    serde_json::from_str(&daemons.send(request, PERMITTED).await.1).unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn r_771_the_command_line_may_copy_but_not_use_the_roots_of_the_app(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::served(&pool, now).await;
    let command_line = command_line(&daemons).await;

    let copy = daemons
        .graphql(Some(&command_line), COPY, copy_of_pve())
        .await;
    assert_eq!(
        code(&copy),
        "UNAVAILABLE",
        "allowed, and the node is down: {copy}"
    );
    let sources = daemons
        .graphql(Some(&command_line), SOURCES, json!({}))
        .await;
    assert_eq!(
        sources["data"]["agentSignInSources"],
        json!([]),
        "{sources}"
    );

    let bot = json!({ "id": "0192f5c4-6f1e-4a3b-9c2d-5e8f1a2b3c4e" });
    for (query, variables) in [(ASKERS, bot), (HUB_COPIES, json!({})), (REMOVE, json!({}))] {
        let refused = daemons.graphql(Some(&command_line), query, variables).await;
        assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
        assert!(
            message(&refused).contains("Anima app or a browser"),
            "{refused}"
        );
    }
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn mcp_004_an_api_key_and_an_agent_cannot_copy_or_list_the_sources(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::served(&pool, now).await;
    let key = api_key(&daemons, "WRITE", now).await;
    for (query, variables) in [(COPY, copy_of_pve()), (SOURCES, json!({}))] {
        let by_key = daemons.graphql(Some(&key), query, variables.clone()).await;
        assert_eq!(code(&by_key), "FORBIDDEN", "{by_key}");
        let by_agent = as_agent(&daemons, query, variables).await;
        assert_eq!(code(&by_agent), "FORBIDDEN", "{by_agent}");
    }
}
