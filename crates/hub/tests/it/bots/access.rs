//! Who may change a bot (Section 6.15.1, "Tokens, tiers and MCP tools"): a write token, also an
//! API key of scope WRITE, for each change but "Who may ask", which is a person's only
//! (THR-262, THR-268, OD-THR141 B).

use serde_json::json;
use sqlx::PgPool;

use super::{Bots, DELETE, askers_query, change_query, code, confirm_query, input, make_query};

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th189_a_write_key_makes_changes_confirms_and_deletes_a_bot(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let key = bots.key("WRITE").await;
    let post = |query: String, variables| {
        let (hub, key) = (&bots.hub, key.clone());
        async move { hub.post(Some(&key), &query, variables).await }
    };

    let made = post(
        make_query(),
        json!({ "input": input("nightly", "Fix the build.") }),
    )
    .await;
    let bot = &made["data"]["makeBot"];
    assert_eq!(bot["state"], "WAITING", "{made}");
    assert_eq!(bot["reason"], "TERMS_NOT_CONFIRMED");
    assert_eq!(bot["handle"], "@anima-nightly");
    assert_eq!(bot["workerCaution"], 16);
    let id = bot["id"].clone();

    let changed = post(
        change_query(),
        json!({ "id": id, "revision": 1, "input": input("nightly", "Fix the tests.") }),
    )
    .await;
    assert_eq!(changed["data"]["changeBot"]["revision"], 2, "{changed}");

    let confirmed = post(confirm_query(), json!({ "id": id, "revision": 2 })).await;
    let bot = &confirmed["data"]["confirmBotTerms"];
    assert_eq!(bot["state"], "ACTIVE", "{confirmed}");
    assert_eq!(bot["terms"]["revision"], 2);
    assert_eq!(bot["terms"]["program"], "codex");

    let deleted = post(DELETE.to_owned(), json!({ "id": id, "confirm": "nightly" })).await;
    assert_eq!(deleted["data"]["deleteBot"], id, "{deleted}");
    let actors: Vec<(String, String)> = sqlx::query_as(
        "SELECT change->>'action', token_kind FROM events.audit_log \
         WHERE target_type = 'bot' ORDER BY at, id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let actions: Vec<&str> = actors.iter().map(|(action, _)| action.as_str()).collect();
    assert_eq!(
        actions,
        ["bot.make", "bot.change", "bot.terms", "bot.delete"]
    );
    assert!(
        actors.iter().all(|(_, kind)| kind == "api_key"),
        "{actors:?}"
    );
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th189_who_may_ask_is_refused_to_an_api_key_and_to_a_declared_agent(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let id = bots.make("asked", "Answer the issue.").await["id"].clone();
    let variables = json!({ "id": id, "revision": 1, "accounts": ["583231", "9"] });

    let key = bots.key("WRITE").await;
    let by_key = bots
        .hub
        .post(Some(&key), &askers_query(), variables.clone())
        .await;
    assert_eq!(code(&by_key), "FORBIDDEN", "{by_key}");
    let by_agent = bots.as_agent(&askers_query(), variables.clone()).await;
    assert_eq!(code(&by_agent), "FORBIDDEN", "{by_agent}");

    let by_person = bots.post(&askers_query(), variables).await;
    let bot = &by_person["data"]["setBotAskers"];
    assert_eq!(
        bot["askers"],
        json!([{ "account": "9", "login": null }, { "account": "583231", "login": null }]),
        "{by_person}"
    );
    assert_eq!(bot["revision"], 2);
    let change: serde_json::Value = sqlx::query_scalar(
        "SELECT change FROM events.audit_log WHERE change->>'action' = 'bot.askers'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(change["added"], json!(["9", "583231"]));
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn th189_a_read_key_reads_bots_and_changes_none(pool: PgPool) {
    let bots = Bots::new(&pool).await;
    let id = bots.make("reader", "Read the logs.").await["id"].clone();
    let key = bots.key("READ").await;

    let read = bots
        .hub
        .post(
            Some(&key),
            "query($id: ID!) { bots { name } bot(id: $id) { name instructions } }",
            json!({ "id": id }),
        )
        .await;
    assert_eq!(
        read["data"]["bots"],
        json!([{ "name": "reader" }]),
        "{read}"
    );
    assert_eq!(read["data"]["bot"]["instructions"], "Read the logs.");

    let pause = "mutation($id: ID!) { pauseBot(id: $id) { id } }";
    for (query, variables) in [
        (make_query(), json!({ "input": input("second", "Text.") })),
        (pause.to_owned(), json!({ "id": id })),
        (confirm_query(), json!({ "id": id, "revision": 1 })),
        (DELETE.to_owned(), json!({ "id": id, "confirm": "reader" })),
    ] {
        let refused = bots.hub.post(Some(&key), &query, variables).await;
        assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
    }
}
