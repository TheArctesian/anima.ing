//! Clients from before private jobs: the CLI's own documents, as `anima job list --json`, MCP
//! and `anima release` send them, over a person login (A5f, D-23). A read key cannot send
//! the whole `work.graphql`, because the document also holds `stopJob`, so the key sends
//! one operation of it alone, as one document for each operation would.

use anima_hub::fleet::{builds, sessions};
use axum::{
    body::Body,
    http::{Request, header},
};
use chrono::TimeDelta;
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use super::cluster::{Site, pool_as};
use crate::hub::{Hub, set_operator, start};

// The CLI's own files, read when the hub tests compile. A change only to these files compiles
// the hub tests only on GitHub. The correction of the defect of the read key (one document
// for each operation) changes these documents, so this test changes with it.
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

impl Call {
    /// The whole document, as `graphql_client` sends it.
    fn whole(self, variables: &Value) -> Value {
        json!({"query": self.0, "operationName": self.1, "variables": variables})
    }

    /// Only the named operation and the fragments of the document.
    fn alone(self, variables: &Value) -> Value {
        let mut kept = String::new();
        let mut keep = false;
        for line in self.0.lines() {
            if line.starts_with(char::is_alphabetic) {
                keep =
                    line.starts_with("fragment ") || line.split([' ', '(']).nth(1) == Some(self.1);
            }
            if keep {
                kept.push_str(line);
                kept.push('\n');
            }
        }
        json!({"query": kept, "operationName": self.1, "variables": variables})
    }
}

pub struct Clients {
    token: String,
    key: String,
    seen: Vec<Value>,
}

impl Clients {
    /// Two ordinary jobs, a login and a read key, and what they show before the store exists.
    pub async fn enrol(pool: &PgPool, site: &Site) -> Self {
        set_operator(pool).await;
        crate::projects::set_projects(pool, true).await;
        ordinary_jobs(pool).await;
        let reader = pool_as(Some(&site.hub), &site.source).await;
        let hub = Hub::new(&reader, start());
        let token = hub.token().await;
        let mut clients = Self {
            key: read_key(&hub, &token).await,
            token,
            seen: Vec::new(),
        };
        clients.seen = clients.replies(&hub, &reader).await;
        reader.close().await;
        ordinary(&clients.seen);
        clients
    }

    /// The same login and key, over `pool`, see exactly what they saw before.
    pub async fn unchanged(&self, pool: &PgPool) {
        let hub = Hub::new(pool, start());
        assert_eq!(self.replies(&hub, pool).await, self.seen);
    }

    /// Pages, the exports, placement, counts, logs and cancellation, in a fixed order.
    async fn replies(&self, hub: &Hub, pool: &PgPool) -> Vec<Value> {
        let (login, key) = (Some(self.token.as_str()), Some(self.key.as_str()));
        let page = |after: Value| json!({"first": 1, "after": after, "projectId": PROJECT});
        let first = ask(hub, login, LIST.whole(&page(Value::Null))).await;
        let after = first["data"]["jobs"]["pageInfo"]["endCursor"].clone();
        let mut seen = vec![
            first,
            ask(hub, login, LIST.whole(&page(after))).await,
            ask(hub, login, LIST.whole(&json!({"first": 100}))).await,
            ask(hub, key, LIST.alone(&json!({"first": 100}))).await,
            ask(hub, login, PLACEMENT.whole(&json!({"project": PROJECT}))).await,
            json!({
                "builds": builds::running_jobs(pool).await.unwrap(),
                "liveSessions": sessions::live_total(pool).await.unwrap(),
            }),
        ];
        for id in PRIVATE {
            for call in [DETAIL, STOP, STATUS, LOG, CANCEL] {
                seen.push(ask(hub, login, call.whole(&json!({"id": id}))).await);
            }
            seen.push(ask(hub, key, DETAIL.alone(&json!({"id": id}))).await);
        }
        seen
    }
}

/// The baseline is the ordinary view, so a later equality cannot pass on errors alone.
fn ordinary(seen: &[Value]) {
    let nodes = |reply: &Value| reply["data"]["jobs"]["nodes"].as_array().map(Vec::len);
    let next = |reply: &Value| reply["data"]["jobs"]["pageInfo"]["hasNextPage"].clone();
    assert_eq!(next(&seen[0]), true, "{seen:?}");
    assert_eq!(next(&seen[1]), false, "{seen:?}");
    assert_eq!(nodes(&seen[2]), Some(2), "{seen:?}");
    assert_eq!(nodes(&seen[3]), Some(2), "{seen:?}");
    for private in seen[6..].chunks(6) {
        assert_eq!(private[0], json!({"data": {"job": null}}));
        assert_eq!(private[1], json!({"data": {"stopJob": false}}));
        assert_eq!(private[2], json!({"data": {"sourceBuild": null}}));
        assert_eq!(private[4]["errors"][0]["extensions"]["code"], "NOT_FOUND");
        assert_eq!(private[5], json!({"data": {"job": null}}));
    }
}

async fn ask(hub: &Hub, token: Option<&str>, body: Value) -> Value {
    let mut request = Request::post("/graphql").header(header::CONTENT_TYPE, "application/json");
    if let Some(token) = token {
        request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
    }
    let (status, text) = hub
        .send(request.body(Body::from(body.to_string())).unwrap())
        .await;
    assert!(
        status.is_success(),
        "{}: {status} {text}",
        body["operationName"]
    );
    serde_json::from_str(&text).unwrap()
}

async fn read_key(hub: &Hub, token: &str) -> String {
    let input = json!({"input": {"name": "old client", "scope": "READ", "madeFor": "USER",
        "expiresAt": start() + TimeDelta::days(30)}});
    let made = hub
        .post(
            Some(token),
            "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }",
            input,
        )
        .await;
    made["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap_or_else(|| panic!("{made}"))
        .to_owned()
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
