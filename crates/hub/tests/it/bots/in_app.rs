//! The roots of bots that only the person in the Anima app or a browser may use: "Who may ask" and
//! the copies of sign-ins on the hub. The hub refuses the token of the command line for them, as it
//! refuses an API key and a request that declares an AI agent (R-NEW-codev6i, TH198 finding 4);
//! and a copy goes with the node that it came from (TH198, finding 5).

use serde_json::json;
use sqlx::PgPool;

use super::{Bots, DEVICE, askers_query, code};

const LIST: &str = "{ hubAgentSignIns { program } }";
const REMOVE: &str = "mutation($program: AgentThreadLaunchProgram!) { \
    removeHubAgentSignIn(program: $program) }";

async fn copies(pool: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM bots.hub_sign_ins")
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn r_codev6i_the_token_of_the_command_line_cannot_use_a_root_of_the_person_in_the_app(
    pool: PgPool,
) {
    let bots = Bots::new(&pool).await;
    let id = bots.make("asked", "Answer the issue.").await["id"].clone();
    let command_line = bots.command_line().await;
    let asked = json!({ "id": id, "revision": 1, "accounts": ["9"] });
    for (query, variables) in [
        (askers_query(), asked.clone()),
        (LIST.to_owned(), json!({})),
        (REMOVE.to_owned(), json!({ "program": "codex" })),
    ] {
        let refused = bots.hub.post(Some(&command_line), &query, variables).await;
        assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
        let message = refused["errors"][0]["message"].as_str().unwrap();
        assert!(message.contains("Anima app or a browser"), "{message}");
    }
    assert_eq!(copies(&pool).await, 1, "no refused call removed the copy");
    let read = bots
        .hub
        .post(Some(&command_line), "{ bots { name } }", json!({}))
        .await;
    assert_eq!(read["data"]["bots"], json!([{ "name": "asked" }]), "{read}");

    let by_app = bots.post(&askers_query(), asked).await;
    assert_eq!(by_app["data"]["setBotAskers"]["revision"], 2, "{by_app}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../fixtures", scripts("devices"))
)]
async fn th198_a_copy_of_a_sign_in_goes_with_the_node_that_it_came_from(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    assert_eq!(copies(&pool).await, 1);
    let deleted = bots
        .post(
            "mutation($id: ID!) { deleteDevice(id: $id) }",
            json!({ "id": DEVICE }),
        )
        .await;
    assert_eq!(deleted["data"]["deleteDevice"], DEVICE, "{deleted}");
    assert_eq!(copies(&pool).await, 0);
    let cause: String = sqlx::query_scalar(
        "SELECT change->>'cause' FROM events.audit_log \
         WHERE change->>'action' = 'agent.sign_in.remove'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(cause, "device_removed");
}
