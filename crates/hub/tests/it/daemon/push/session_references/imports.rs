//! The import of a session into Code (TH208, Section 6.16.1, OD-THR148 A): a mark on one
//! reference, which the hub keeps when the node no longer lists the session, with an audit entry
//! that holds no title; an API key of scope READ cannot import.

use serde_json::{Value, json};
use sqlx::PgPool;

use super::{list, listed, pushed, reference};
use crate::daemon::{
    batches::time,
    harness::{Daemons, PVE_01, api_key, pushing_now},
};

const IMPORT: &str = "mutation($id: ID!) { importAgentSession(reference: $id) { \
    id sessionId importedAt listed } }";
const FORGET: &str = "mutation($id: ID!) { removeAgentSessionImport(reference: $id) }";

fn id_of(page: &Value, session: &str) -> Value {
    page["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["sessionId"] == session)
        .unwrap_or_else(|| panic!("{session} in {page}"))["id"]
        .clone()
}

async fn audit_and_events(pool: &PgPool) -> String {
    sqlx::query_scalar(
        "SELECT coalesce(string_agg(t, ' '), '') FROM ( \
         SELECT message AS t FROM events.event_log UNION ALL \
         SELECT change::text FROM events.audit_log) logs",
    )
    .fetch_one(pool)
    .await
    .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th208_an_imported_reference_stays_when_the_node_no_longer_lists_it(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let at = time(now);
    let first = list(
        1,
        &[
            reference("a1", "github.com/acme/app", &at),
            reference("b2", "github.com/acme/app", &at),
        ],
    );
    pushed(&daemons, &token, (PVE_01, now), first).await;
    let page = listed(&daemons, &daemons.operator, json!({ "first": 50 })).await;
    let (a1, b2) = (id_of(&page, "a1"), id_of(&page, "b2"));

    let writer = api_key(&daemons, "WRITE", now).await;
    let imported = daemons
        .graphql(Some(&writer), IMPORT, json!({ "id": a1 }))
        .await;
    assert!(imported["errors"].is_null(), "{imported}");
    let marked = &imported["data"]["importAgentSession"];
    assert_eq!(marked["listed"], true);
    assert!(marked["importedAt"].is_string());
    let again = daemons.operate(IMPORT, json!({ "id": a1 })).await;
    assert_eq!(
        again["data"]["importAgentSession"]["importedAt"], marked["importedAt"],
        "importing an imported session returns it unchanged"
    );

    pushed(
        &daemons,
        &token,
        (PVE_01, now),
        list(2, &[reference("c3", "github.com/acme/app", &at)]),
    )
    .await;
    let inbox = listed(
        &daemons,
        &daemons.operator,
        json!({ "first": 50, "imported": true }),
    )
    .await;
    assert_eq!(inbox["nodes"].as_array().unwrap().len(), 1, "{inbox}");
    assert_eq!(inbox["nodes"][0]["id"], a1);
    assert_eq!(inbox["nodes"][0]["listed"], false, "the node dropped it");
    let others = listed(
        &daemons,
        &daemons.operator,
        json!({ "first": 50, "imported": false }),
    )
    .await;
    let ids: Vec<_> = others["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| node["sessionId"].clone())
        .collect();
    assert_eq!(ids, [json!("c3")], "b2 was not imported, so it went");
    assert_eq!(
        daemons.operate(IMPORT, json!({ "id": b2 })).await["errors"][0]["extensions"]["code"],
        "NOT_FOUND"
    );

    let forgot = daemons
        .graphql(Some(&writer), FORGET, json!({ "id": a1 }))
        .await;
    assert_eq!(forgot["data"]["removeAgentSessionImport"], true, "{forgot}");
    let all = listed(&daemons, &daemons.operator, json!({ "first": 50 })).await;
    assert_eq!(
        all["nodes"].as_array().unwrap().len(),
        1,
        "an unlisted reference goes with its import mark"
    );

    let logs = audit_and_events(&pool).await;
    assert!(logs.contains("agent.session.import"), "{logs}");
    assert!(logs.contains("agent.session.forget"), "{logs}");
    assert!(
        !logs.contains("Session a1"),
        "no title in the audit or events: {logs}"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../../fixtures", scripts("devices"))
)]
async fn th208_a_listed_reference_keeps_its_row_when_forgotten_and_a_read_key_cannot_import(
    pool: PgPool,
) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let at = time(now);
    pushed(
        &daemons,
        &token,
        (PVE_01, now),
        list(1, &[reference("a1", "github.com/acme/app", &at)]),
    )
    .await;
    let page = listed(&daemons, &daemons.operator, json!({ "first": 50 })).await;
    let a1 = id_of(&page, "a1");

    let reader = api_key(&daemons, "READ", now).await;
    for query in [IMPORT, FORGET] {
        let refused = daemons
            .graphql(Some(&reader), query, json!({ "id": a1 }))
            .await;
        assert_eq!(
            refused["errors"][0]["extensions"]["code"], "FORBIDDEN",
            "{refused}"
        );
    }
    let unknown = daemons
        .operate(
            IMPORT,
            json!({ "id": "00000000-0000-4000-8000-0000000000ff" }),
        )
        .await;
    assert_eq!(unknown["errors"][0]["extensions"]["code"], "NOT_FOUND");

    let never = daemons.operate(FORGET, json!({ "id": a1 })).await;
    assert_eq!(never["data"]["removeAgentSessionImport"], false);
    daemons.operate(IMPORT, json!({ "id": a1 })).await;
    let forgot = daemons.operate(FORGET, json!({ "id": a1 })).await;
    assert_eq!(forgot["data"]["removeAgentSessionImport"], true);
    let kept = listed(&daemons, &daemons.operator, json!({ "first": 50 })).await;
    assert_eq!(kept["nodes"][0]["id"], a1, "the node still lists it");
    assert_eq!(kept["nodes"][0]["importedAt"], Value::Null);
}
