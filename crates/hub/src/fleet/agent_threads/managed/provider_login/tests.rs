use super::{Login, Provider, Replies, Subscription};
use crate::{
    clock::{Clock, FixedClock},
    fleet::{
        access::Identity,
        events::{Actor, Operator},
        targets::AddressPolicy,
    },
    ids::DeviceId,
};
use async_graphql::{EmptyMutation, Request, Schema, SimpleObject};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, TimeDelta, Utc};
use futures_util::StreamExt as _;
use sqlx::PgPool;
use std::{sync::Arc, time::Duration};
use tokio::{
    io::{AsyncBufReadExt as _, AsyncWriteExt as _, BufReader},
    net::UnixListener,
};
use uuid::Uuid;

const ADDRESS: &str = "fd41:4e49:4d41::7";

#[derive(Default, SimpleObject)]
pub(crate) struct Query {
    ready: bool,
}
type SignInSchema = Schema<Query, EmptyMutation, Subscription>;

pub(crate) struct Workspace {
    pub(crate) device: DeviceId,
    pub(crate) id: Uuid,
    pub(crate) principal: Uuid,
    pub(crate) now: DateTime<Utc>,
}

impl Workspace {
    pub(crate) async fn seed(pool: &PgPool) -> Self {
        let row = Self {
            device: "0190a000-0000-7000-8002-000000000002".parse().unwrap(),
            id: Uuid::now_v7(),
            principal: Uuid::now_v7(),
            now: Utc::now(),
        };
        sqlx::query("UPDATE devices.devices SET host=$2 WHERE id=$1")
            .bind(row.device)
            .bind(ADDRESS)
            .execute(pool)
            .await
            .unwrap();
        sqlx::query("INSERT INTO agent_threads.workspaces (device_id,workspace,generation,ready,enabled,seen_at) VALUES ($1,$2,1,true,true,$3)")
            .bind(row.device).bind(row.id).bind(row.now).execute(pool).await.unwrap();
        sqlx::query("INSERT INTO agent_threads.workspace_owners (device_id,workspace,principal,created_at) VALUES ($1,$2,$3,$4)")
            .bind(row.device).bind(row.id).bind(row.principal).bind(row.now).execute(pool).await.unwrap();
        row
    }

    pub(crate) fn sign_in(&self, provider: &str) -> Request {
        Identity::for_tests(
            Operator { id: self.principal.into(), name: "fixture".to_owned(), actor: Actor::for_tests() },
            self.now + TimeDelta::hours(1),
        ).attach(Request::new(format!(
            r#"subscription {{ managedCodeProviderLogin(device: "{}", input: {{ workspace: "{}", generation: "1", provider: "{provider}" }}) }}"#,
            self.device, self.id,
        )))
    }
}

pub(crate) async fn accept_login(
    listener: &UnixListener,
) -> (Login, BufReader<tokio::net::UnixStream>) {
    let (stream, _) = listener.accept().await.unwrap();
    let mut stream = BufReader::new(stream);
    let mut line = String::new();
    stream.read_line(&mut line).await.unwrap();
    let prefix = format!("provider {ADDRESS} ");
    let raw = URL_SAFE_NO_PAD
        .decode(line.trim_end().strip_prefix(&prefix).unwrap())
        .unwrap();
    (serde_json::from_slice(&raw).unwrap(), stream)
}

async fn check_open(
    schema: &SignInSchema,
    listener: &UnixListener,
    workspace: &Workspace,
    provider: &str,
) {
    let reuse = provider.ends_with("-auto");
    let mut response = Box::pin(schema.execute_stream(workspace.sign_in(provider)));
    let peer = async {
        let (login, mut pipe) = accept_login(listener).await;
        assert_eq!(login.workspace, workspace.id);
        assert_eq!(login.principal, workspace.principal);
        assert_eq!(login.generation, 1);
        assert_eq!(login.reuse, reuse);
        assert_eq!(
            matches!(login.provider, Provider::Claude),
            provider.starts_with("claude")
        );
        assert!(
            login.valid(workspace.now - TimeDelta::seconds(2)),
            "a node clock two seconds behind accepts a fresh sign-in"
        );
        assert!(
            login.valid(workspace.now + TimeDelta::seconds(2)),
            "a node clock two seconds ahead accepts a fresh sign-in"
        );
        assert!(
            !login.valid(workspace.now + TimeDelta::seconds(15)),
            "an undelivered opening expires"
        );
        pipe.write_all(if reuse {
            b"ok\n{\"state\":\"already-signed-in\"}\n"
        } else {
            b"ok\n{\"state\":\"failed\"}\n"
        })
        .await
        .unwrap();
    };
    let (result, ()) = tokio::time::timeout(Duration::from_secs(5), async {
        tokio::join!(response.next(), peer)
    })
    .await
    .unwrap();
    let result = result.unwrap();
    assert!(result.errors.is_empty(), "{:?}", result.errors);
    assert_eq!(
        result.data.into_json().unwrap()["managedCodeProviderLogin"]["state"],
        if reuse { "succeeded" } else { "failed" }
    );
}

#[sqlx::test(
    migrator = "crate::MIGRATIONS",
    fixtures(path = "../../../../../tests/fixtures", scripts("devices"))
)]
async fn managed_sign_in_openings_fit_the_node_deadline_under_clock_skew(pool: PgPool) {
    let workspace = Workspace::seed(&pool).await;
    let folder = tempfile::tempdir().unwrap();
    let dial = folder.path().join("dial");
    let listener = UnixListener::bind(&dial).unwrap();
    let schema = Schema::build(Query::default(), EmptyMutation, Subscription)
        .data(pool)
        .data(Arc::new(FixedClock(workspace.now)) as Arc<dyn Clock>)
        .data(AddressPolicy::default().reaching_link(Some(dial)))
        .data(Replies::default())
        .finish();
    for provider in ["codex", "claude", "codex-auto", "claude-auto"] {
        check_open(&schema, &listener, &workspace, provider).await;
    }
}
