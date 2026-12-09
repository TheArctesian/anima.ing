//! The references to the agent sessions of a node (TH200, THR-286, THR-287, K8 Section 13.1): a
//! newer list replaces the older one, a malformed one refuses the batch, and the list filters and
//! pages by the last activity.

mod imports;
mod not_shared;
mod reads;

use axum::http::StatusCode;
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::daemon::{
    batches::{cpu_batch, samples_of, time},
    harness::{DOCKER_HOST, Daemons, PVE_01, pushing_now, refusal},
};

const LIST: &str = "query($device: ID, $program: String, $project: String, $imported: Boolean, $first: Int!, $after: String) { \
    agentSessionReferences(device: $device, program: $program, project: $project, imported: $imported, first: $first, after: $after) { \
    nodes { id deviceId program sessionId repository title startedAt activityAt importedAt listed } \
    pageInfo { hasNextPage endCursor } } }";

fn reference(id: &str, repository: &str, at: &str) -> Value {
    json!({
        "program": "claude_code",
        "id": id,
        "repository": repository,
        "title": format!("Session {id}"),
        "startedAt": at,
        "activityAt": at,
    })
}

fn list(revision: i64, sessions: &[Value]) -> Value {
    json!({ "revision": revision, "sessions": sessions })
}

async fn pushed(
    daemons: &Daemons,
    token: &str,
    (device, now): (&str, DateTime<Utc>),
    sessions: Value,
) -> Value {
    let mut batch = cpu_batch(device, now, 5.0);
    batch["sessionReferences"] = sessions;
    let (status, body) = daemons.push(token, &batch).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    serde_json::from_str::<Value>(&body).unwrap()["sessionReferences"].clone()
}

async fn listed(daemons: &Daemons, token: &str, variables: Value) -> Value {
    let answer = daemons.graphql(Some(token), LIST, variables).await;
    assert!(answer["errors"].is_null(), "{answer}");
    answer["data"]["agentSessionReferences"].clone()
}

fn ids(page: &Value) -> Vec<String> {
    page["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|node| node["sessionId"].as_str().unwrap().to_owned())
        .collect()
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn th200_a_newer_list_replaces_the_older_one_and_an_older_one_is_ignored(pool: PgPool) {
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
    assert_eq!(
        pushed(&daemons, &token, (PVE_01, now), first.clone()).await,
        json!({ "revision": 1 })
    );
    let kept = listed(&daemons, &daemons.operator, json!({ "first": 50 })).await;
    let b2 = kept["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["sessionId"] == "b2")
        .unwrap()["id"]
        .clone();

    let second = list(
        2,
        &[
            reference("b2", "github.com/acme/app", &at),
            reference("c3", "github.com/acme/web", &at),
        ],
    );
    assert_eq!(
        pushed(&daemons, &token, (PVE_01, now), second).await,
        json!({ "revision": 2 })
    );
    assert_eq!(
        pushed(&daemons, &token, (PVE_01, now), first).await,
        json!({ "revision": 2 })
    );

    let page = listed(&daemons, &daemons.operator, json!({ "first": 50 })).await;
    let mut now_listed = ids(&page);
    now_listed.sort();
    assert_eq!(now_listed, ["b2", "c3"]);
    let b2_again = page["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .find(|node| node["sessionId"] == "b2")
        .unwrap()["id"]
        .clone();
    assert_eq!(
        b2_again, b2,
        "a reference keeps its ID while it stays in the list"
    );
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn th200_a_malformed_list_refuses_the_whole_batch(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let token = daemons.token_for(PVE_01).await;
    let mut batch = cpu_batch(PVE_01, now, 5.0);
    batch["sessionReferences"] = list(1, &[reference("bad id", "github.com/acme/app", &time(now))]);
    assert_eq!(
        daemons.push(&token, &batch).await,
        (StatusCode::BAD_REQUEST, refusal("MALFORMED"))
    );
    assert_eq!(samples_of(&pool, PVE_01).await, 0);
    let page = listed(&daemons, &daemons.operator, json!({ "first": 50 })).await;
    assert_eq!(ids(&page), Vec::<String>::new());
}

#[sqlx::test(
    migrator = "anima_hub::MIGRATIONS",
    fixtures(path = "../../../fixtures", scripts("devices"))
)]
async fn th200_references_filter_by_node_and_project_and_page_by_activity(pool: PgPool) {
    let now = pushing_now(&pool).await;
    let daemons = Daemons::at(&pool, now).await;
    let (pve, docker) = (
        daemons.token_for(PVE_01).await,
        daemons.token_for(DOCKER_HOST).await,
    );
    let older = time(now - chrono::TimeDelta::minutes(5));
    let newer = time(now);
    pushed(
        &daemons,
        &pve,
        (PVE_01, now),
        list(
            1,
            &[
                reference("a1", "github.com/acme/app", &older),
                reference("b2", "github.com/acme/web", &newer),
            ],
        ),
    )
    .await;
    pushed(
        &daemons,
        &docker,
        (DOCKER_HOST, now),
        list(1, &[reference("c3", "github.com/acme/app", &newer)]),
    )
    .await;

    let of_node = listed(
        &daemons,
        &daemons.operator,
        json!({ "first": 50, "device": PVE_01 }),
    )
    .await;
    assert_eq!(ids(&of_node), ["b2", "a1"]);
    let mut of_project = ids(&listed(
        &daemons,
        &daemons.operator,
        json!({ "first": 50, "project": "github.com/acme/app" }),
    )
    .await);
    of_project.sort();
    assert_eq!(of_project, ["a1", "c3"]);

    let first = listed(&daemons, &daemons.operator, json!({ "first": 2 })).await;
    assert_eq!(first["pageInfo"]["hasNextPage"], true);
    let rest = listed(
        &daemons,
        &daemons.operator,
        json!({ "first": 2, "after": first["pageInfo"]["endCursor"] }),
    )
    .await;
    assert_eq!(ids(&rest), ["a1"]);
    assert_eq!(rest["pageInfo"]["hasNextPage"], false);
}
