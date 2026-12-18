//! Clients from before private jobs: the CLI's own documents, as `anima job list --json`, MCP
//! and `anima release` send them, over a person login (A5f, D-23). A read key cannot send
//! `work.graphql` at all, because the document also holds `stopJob`.

use anima_hub::fleet::{builds, sessions};
use axum::{
    body::Body,
    http::{Request, header},
};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::cluster::{Site, pool_as};
use crate::hub::{Hub, set_operator, start};

macro_rules! cli {
    ($path:literal) => {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../anima-cli/src/",
            $path
        ))
    };
}

const WORK: &str = cli!("jobs/work.graphql");
const LIST: Call = Call(WORK, "JobList");
const DETAIL: Call = Call(WORK, "JobDetail");
const STOP: Call = Call(WORK, "JobStop");
const STATUS: Call = Call(cli!("projects/build_status.graphql"), "SourceBuildStatus");
const PLACEMENT: Call = Call(
    cli!("projects/builds/placement.graphql"),
    "ProjectBuildPlacementGet",
);
const LOG: Call = Call(cli!("releases/log.graphql"), "BuildJobLog");
const CANCEL: Call = Call(cli!("releases/cancel.graphql"), "ReleaseCancel");

/// The A5e fixture's decision, its exact recovery handle and its project.
const PRIVATE: [Uuid; 2] = [Uuid::from_u128(6), Uuid::from_u128(7)];
const PROJECT: Uuid = Uuid::from_u128(16);

/// A whole client document and the operation it names.
#[derive(Clone, Copy)]
struct Call(&'static str, &'static str);

pub struct Clients {
    token: String,
    seen: Vec<Value>,
}

impl Clients {
    /// Two ordinary jobs, a login, and what it shows before the store exists.
    pub async fn enrol(pool: &PgPool, site: &Site) -> Self {
        set_operator(pool).await;
        crate::projects::set_projects(pool, true).await;
        ordinary_jobs(pool).await;
        let reader = pool_as(Some(&site.hub), &site.source).await;
        let hub = Hub::new(&reader, start());
        let mut clients = Self {
            token: hub.token().await,
            seen: Vec::new(),
        };
        clients.seen = clients.replies(&hub, &reader).await;
        reader.close().await;
        ordinary(&clients.seen);
        clients
    }

    /// The same login, over `pool`, sees exactly what it saw before.
    pub async fn unchanged(&self, pool: &PgPool) {
        let hub = Hub::new(pool, start());
        assert_eq!(self.replies(&hub, pool).await, self.seen);
    }

    /// Pages, the export, placement, counts, logs and cancellation, in a fixed order.
    async fn replies(&self, hub: &Hub, pool: &PgPool) -> Vec<Value> {
        let login = Some(self.token.as_str());
        let first = ask(hub, login, LIST, json!({"first": 1, "projectId": PROJECT})).await;
        let after = first["data"]["jobs"]["pageInfo"]["endCursor"].clone();
        let mut seen = vec![
            first,
            ask(
                hub,
                login,
                LIST,
                json!({"first": 1, "after": after, "projectId": PROJECT}),
            )
            .await,
            ask(hub, login, LIST, json!({"first": 100})).await,
            ask(hub, login, PLACEMENT, json!({"project": PROJECT})).await,
            json!({
                "builds": builds::running_jobs(pool).await.unwrap(),
                "liveSessions": sessions::live_total(pool).await.unwrap(),
            }),
        ];
        for id in PRIVATE {
            for call in [DETAIL, STOP, STATUS, LOG, CANCEL] {
                seen.push(ask(hub, login, call, json!({"id": id})).await);
            }
        }
        seen
    }
}

/// The baseline is the ordinary view, so a later equality cannot pass on errors alone.
fn ordinary(seen: &[Value]) {
    let jobs = |reply: &Value| reply["data"]["jobs"].clone();
    assert_eq!(jobs(&seen[0])["pageInfo"]["hasNextPage"], true, "{seen:?}");
    assert_eq!(jobs(&seen[1])["pageInfo"]["hasNextPage"], false, "{seen:?}");
    assert_eq!(
        jobs(&seen[2])["nodes"].as_array().map(Vec::len),
        Some(2),
        "{seen:?}"
    );
    for private in seen[5..].chunks(5) {
        assert_eq!(private[0], json!({"data": {"job": null}}));
        assert_eq!(private[1], json!({"data": {"stopJob": false}}));
        assert_eq!(private[2], json!({"data": {"sourceBuild": null}}));
        assert_eq!(private[4]["errors"][0]["extensions"]["code"], "NOT_FOUND");
    }
}

async fn ask(hub: &Hub, token: Option<&str>, call: Call, variables: Value) -> Value {
    let Call(document, operation) = call;
    let body = json!({"query": document, "operationName": operation, "variables": variables});
    let mut request = Request::post("/graphql").header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let (status, text) = hub
        .send(request.body(Body::from(body.to_string())).unwrap())
        .await;
    assert!(status.is_success(), "{operation}: {status} {text}");
    serde_json::from_str(&text).unwrap()
}

/// Two finished manual builds of the fixture's project, a minute apart.
async fn ordinary_jobs(pool: &PgPool) {
    sqlx::query(
        "INSERT INTO jobs.jobs (id, work_type, kind, os, architecture, project_id, forge, owner,
            name, parameters, limit_seconds, limit_idle_seconds, limit_memory_bytes,
            limit_disk_bytes, limit_orphan_seconds, state, created_at, state_changed_at,
            attempt, ended_at)
         SELECT j.id, 'build', 'container', 'linux', 'x86_64', $2, 'github', 'me', 'source', $3,
            3900, 300, 2147483648, 22548578304, 90, 'done', t.at, t.at, 1, t.at
         FROM unnest($1::uuid[]) WITH ORDINALITY AS j(id, n)
         CROSS JOIN LATERAL (SELECT now() - j.n * interval '1 minute' AS at) t",
    )
    .bind(vec![Uuid::from_u128(4), Uuid::from_u128(5)])
    .bind(PROJECT)
    .bind(
        json!({"recipe": "source_image_v1", "commit": "cd".repeat(20),
        "target": "linux-x86_64", "strategy": "auto", "trigger": "operator", "origin": "other"}),
    )
    .execute(pool)
    .await
    .unwrap();
}
