//! Task H288 (OD-HOST-127): the install of an entry gives the generated values that the entry
//! names one time, to a person who signed in, and to no API key and no agent. The hub keeps no
//! copy of them: no job record, event or audit entry names one.

use axum::{
    body::Body,
    http::{Request, header},
};
use http_body_util::BodyExt as _;

use super::{PVE_01, PgPool, StatusCode, Value, Work, fetch_for, hosting, json, preparing};
use crate::daemon::harness::PERMITTED;

const INSTALL: &str = "mutation($entry: String!, $device: ID!) { installCatalogueEntry(\
    entryId: $entry, deviceId: $device) { refusal apply { id } shownOnce { variable label \
    value } } }";

/// The answer to the install of `entry` on PVE-01 with the bearer `token`, which declares an AI
/// agent when `agent` is true, and its header `cache-control`.
async fn install(work: &Work, (token, agent): (&str, bool), entry: &str) -> (Value, String) {
    let body = json!({"query": INSTALL, "variables": {"entry": entry, "device": PVE_01}});
    let mut request = Request::post("/graphql")
        .header(header::CONTENT_TYPE, "application/json")
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    if agent {
        request = request.header("anima-actor", "agent");
    }
    let request = request.body(Body::from(body.to_string())).unwrap();
    let response = work.daemons.answer(request, PERMITTED).await;
    let cache = (response.headers().get(header::CACHE_CONTROL))
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    (serde_json::from_slice(&bytes).unwrap(), cache)
}

/// The environment file of the queued item that the daemon of PVE-01 fetches.
async fn environment_of_the_apply(work: &Work) -> String {
    let daemon = work.daemons.token_for(PVE_01).await;
    let (_, item) = work.claim(&daemon, &hosting(PVE_01, &json!([]))).await;
    preparing(work, &daemon, &item).await;
    let fetch = fetch_for(&item, "environment_file");
    let (status, body) = work.post("secret", Some(&daemon), &fetch).await;
    assert_eq!(status, StatusCode::OK);
    body["value"].as_str().unwrap_or_default().to_owned()
}

/// How many rows of the job, event and audit tables hold `value`.
async fn rows_with(pool: &PgPool, value: &str) -> i64 {
    let query = "SELECT (SELECT count(*) FROM jobs.jobs row WHERE row_to_json(row)::text LIKE $1) \
        + (SELECT count(*) FROM events.event_log row WHERE row_to_json(row)::text LIKE $1) \
        + (SELECT count(*) FROM events.audit_log row WHERE row_to_json(row)::text LIKE $1)";
    sqlx::query_scalar::<_, i64>(query)
        .bind(format!("%{value}%"))
        .fetch_one(pool)
        .await
        .unwrap()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h288_a_person_gets_the_named_value_one_time_and_the_hub_keeps_no_copy(pool: PgPool) {
    let work = Work::new(&pool).await;
    let login = work.daemons.operator.clone();
    let (reply, cache) = install(&work, (&login, false), "qdrant").await;
    let answer = &reply["data"]["installCatalogueEntry"];
    assert!(answer["refusal"].is_null(), "{reply}");
    let shown = answer["shownOnce"].as_array().expect("a list");
    assert_eq!(shown.len(), 1, "{reply}");
    assert_eq!(shown[0]["variable"], "QDRANT_API_KEY");
    assert_eq!(shown[0]["label"], "API key for apps that call it");
    let value = shown[0]["value"].as_str().unwrap_or_default().to_owned();
    assert_eq!(value.len(), 64);
    assert_eq!(cache, "no-store");

    let environment = environment_of_the_apply(&work).await;
    assert!(
        environment
            .lines()
            .any(|line| line == format!("QDRANT_API_KEY={value}"))
    );
    assert_eq!(rows_with(&pool, &value).await, 0);
    let status = work
        .daemons
        .operate(
            "query($id: ID!) { applicationApply(id: $id) { id state reason } }",
            json!({"id": answer["apply"]["id"]}),
        )
        .await;
    assert!(!status.to_string().contains(&value), "{status}");
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h288_an_api_key_and_an_agent_get_no_value(pool: PgPool) {
    let work = Work::new(&pool).await;
    let made = work
        .daemons
        .operate(
            "mutation($input:ApiKeyInput!) { createApiKey(input:$input) { secret } }",
            json!({"input":{"name":"installs","scope":"WRITE","madeFor":"USER",
            "expiresAt":work.now() + chrono::TimeDelta::days(14)}}),
        )
        .await;
    let key = made["data"]["createApiKey"]["secret"].as_str().unwrap();
    let login = work.daemons.operator.clone();
    // The queue of a key or an agent is refused before any value is made (R-234), and an
    // answer that held one would still give none (the unit test of `may_see`).
    for (token, agent) in [(key, false), (login.as_str(), true)] {
        let (reply, cache) = install(&work, (token, agent), "qdrant").await;
        assert!(reply["data"].is_null(), "{reply}");
        assert!(!reply.to_string().contains("QDRANT_API_KEY"), "{reply}");
        assert_ne!(cache, "no-store");
    }
    let queued: i64 = sqlx::query_scalar("SELECT count(*) FROM jobs.jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(queued, 0);
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn h288_an_entry_that_names_no_value_shows_none(pool: PgPool) {
    let work = Work::new(&pool).await;
    let login = work.daemons.operator.clone();
    let (reply, cache) = install(&work, (&login, false), "dawarich").await;
    let answer = &reply["data"]["installCatalogueEntry"];
    assert!(answer["apply"]["id"].is_string(), "{reply}");
    assert_eq!(answer["shownOnce"], json!([]));
    assert_ne!(cache, "no-store");
}
