//! `openDirectSession` (K4 Section 15.1). The way of the session itself is tested in the crate, with a link.

use anima_hub::fleet::sessions::Live;
use async_graphql::Variables;
use serde_json::{Value, json};
use sqlx::PgPool;

use super::super::{
    PVE_01,
    harness::{TestSchema, error_json, schema_at, signed_in_from, signed_in_until},
    now,
    starting::{ready, redeem, started},
};

const DOCUMENT: &str = "mutation($session: ID!, $key: String!) { \
    openDirectSession(sessionId: $session, viewerKey: $key) { address hubReason } }";

fn viewer_key() -> String {
    format!("nodekey:{}", "5a".repeat(32))
}

async fn refused(schema: &TestSchema, session: &str, key: &str, client: Option<&str>) -> Value {
    let request = client.map_or_else(
        || signed_in_until(DOCUMENT, 24),
        |client| signed_in_from(DOCUMENT, client, 24),
    );
    let variables = Variables::from_json(json!({ "session": session, "key": key }));
    error_json(&schema.execute(request.variables(variables)).await)["extensions"].clone()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn drs_011_a_client_that_is_not_on_the_link_goes_through_the_hub(pool: PgPool) {
    let live = Live::default();
    let schema = schema_at(&pool, now(), &live);
    ready(&pool, &[PVE_01]).await;
    let ticket = started(&schema, PVE_01).await;

    let variables = json!({ "session": ticket["sessionId"], "key": viewer_key() });
    let request = signed_in_until(DOCUMENT, 24).variables(Variables::from_json(variables));
    let response = schema.execute(request).await;

    assert!(response.errors.is_empty(), "{:?}", response.errors);
    assert_eq!(
        response.http_headers["cache-control"], "no-store",
        "the answer can hold a secret"
    );
    assert_eq!(
        response.data.into_json().unwrap(),
        json!({ "openDirectSession": { "address": null, "hubReason": "CLIENT_NOT_ON_LINK" } })
    );
    redeem(&live, &ticket, now()).expect("the ticket stays good");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn k4_15_1_a_direct_session_needs_a_ticket_of_the_caller_and_a_key_of_the_link(pool: PgPool) {
    let live = Live::default();
    let schema = schema_at(&pool, now(), &live);
    ready(&pool, &[PVE_01]).await;
    let ticket = started(&schema, PVE_01).await;
    let session = ticket["sessionId"].as_str().unwrap();

    let elsewhere = refused(&schema, session, &viewer_key(), Some("10.10.0.99")).await;
    assert_eq!(elsewhere["code"], "NOT_FOUND", "{elsewhere}");
    for (session, key, field) in [
        ("not-a-session", viewer_key().as_str(), "sessionId"),
        (session, "nodekey:5a", "viewerKey"),
    ] {
        let error = refused(&schema, session, key, None).await;
        assert_eq!(error["code"], "VALIDATION", "{error}");
        assert_eq!(error["fields"][0]["field"], field, "{error}");
    }
}
