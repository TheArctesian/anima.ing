//! The real hub on loopback, wired as `main.rs` wires it (NET-003); permitted networks `127.0.0.0/8` (NET-002).

use std::collections::BTreeMap;
use std::io::Write as _;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use anima_hub::{
    DRAIN_LIMIT, Shutdown, all_routes,
    clock::{Clock, SystemClock},
    config,
    engine::sources::{Attempts, INSTALLATION_POLL, INSTALLED_PAGE_WAIT, Reach, Transport},
    fleet::{
        access::{self, Password, listen},
        builds,
        credentials::Vault,
        events::Bus,
        metrics, sessions,
        targets::AddressPolicy,
        vpn,
    },
    schema::Dependencies,
    serve_until,
    work::projects,
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use serde_json::{Value, json};
use sqlx::PgPool;
use tempfile::NamedTempFile;
use tokio::sync::oneshot;

use super::github::Stub;
use crate::kit::Anima;

pub const USERNAME: &str = "operator";
pub const PASSWORD: &str = "correct horse battery staple";

pub struct RealHub {
    pub origin: String,
    stop: Option<oneshot::Sender<()>>,
}

impl Drop for RealHub {
    fn drop(&mut self) {
        if let Some(stop) = self.stop.take() {
            let _ = stop.send(());
        }
    }
}

/// A throwaway key (SEC-004); never a real key.
pub fn vault_key() -> NamedTempFile {
    let mut file = NamedTempFile::new().expect("a key file");
    writeln!(file, "{}", STANDARD.encode([7_u8; 32])).expect("the key written");
    file
}

fn runner() -> anima_hub::fleet::bots::runner::channel::Link {
    anima_hub::fleet::bots::runner::channel::Link::reported(
        anima_hub::fleet::bots::runner::channel::Limits {
            memory_mib: 4096,
            processors: 2.0,
            host_memory_mib: 16_384,
            host_processors: 4,
            free_disk_mib: 10_000,
        },
        2,
    )
}

/// The way out to providers, which no test of a command uses.
fn outbound(
    policy: &AddressPolicy,
    clock: &Arc<dyn Clock>,
) -> Arc<anima_hub::fleet::cloud_servers::Outbound> {
    Arc::new(anima_hub::fleet::cloud_servers::Outbound::new(
        policy.clone(),
        Arc::clone(clock),
    ))
}

async fn dependencies(
    pool: &PgPool,
    vault: Vault,
    sources: Option<Reach>,
    clock: Arc<dyn Clock>,
) -> Dependencies {
    let mut env = BTreeMap::new();
    let networks = (
        "ANIMA_PERMITTED_NETWORKS".to_owned(),
        "127.0.0.0/8".to_owned(),
    );
    env.insert(networks.0, networks.1);
    let config = Arc::new(config::from_env(&env).expect("the configuration"));
    let now = clock.now();
    let password = Password::new(PASSWORD.to_owned());
    access::set_operator(pool, USERNAME, password, now)
        .await
        .expect("the operator");
    access::permit_networks(pool, &config.permitted_networks)
        .await
        .expect("the permitted networks");
    // The SSH test device listens on loopback, which the hub otherwise refuses (R-030); these are
    // the hub's own test switches, never a served hub's.
    let policy = AddressPolicy::new(config.probe_deny.clone()).allowing_loopback();
    let (live, _) = sessions::open(pool, now).await.expect("the sessions");
    Dependencies {
        cloud_caller: outbound(&policy, &clock),
        model_provider: outbound(&policy, &clock),
        computer_claims: anima_hub::fleet::link::ComputerClaims::default(),
        workstream_forge: Arc::new(anima_hub::work::workstreams::facts::Github),
        vpn_broker: None,
        config,
        clock,
        pool: pool.clone(),
        bus: Bus::new(1024),
        vault,
        live: live.reaching_loopback_for_tests().denying(policy.clone()),
        policy,
        metrics_feed: metrics::Feed::new(),
        build_updates: builds::Updates::new(),
        bucket: None,
        vpn_feed: vpn::Feed::new(),
        sources: sources.unwrap_or_else(|| {
            anima_hub::source_reach(Vec::new(), AddressPolicy::default())
                .expect("the source transport")
        }),
        files: anima_hub::engine::files::Store::off(),
        reminders: anima_hub::engine::reminders::Live::default(),
        runner: runner(),
        session_reads: anima_hub::fleet::agent_threads::sessions::Reads::default(),
        thread_arrivals: anima_hub::fleet::agent_threads::Arrivals::default(),
        bot_nodes: Arc::new(anima_hub::fleet::bots::schedule::node::Fixed(
            anima_hub::fleet::bots::schedule::Node {
                up: true,
                takes_work: Some(true),
                threads_here: Some(true),
                silent_since: None,
            },
            Vec::new(),
        )),
        sign_in_copies: anima_hub::fleet::bots::sign_ins::requests::CopyRequests::default(),
        file_turns: anima_hub::fleet::rollout::release::FileTurns::default(),
    }
}

impl RealHub {
    pub async fn start(pool: PgPool) -> Self {
        Self::serve(pool, None, Arc::new(SystemClock)).await
    }

    pub async fn with_clock(pool: PgPool, clock: Arc<dyn Clock>) -> Self {
        Self::serve(pool, None, clock).await
    }

    pub async fn with_github(pool: PgPool) -> (Self, Stub) {
        Self::with_github_polling(pool, INSTALLATION_POLL).await
    }

    pub async fn with_github_polling(pool: PgPool, every: Duration) -> (Self, Stub) {
        let stub = Stub::start(&pool).await;
        let loopback = AddressPolicy::default().allowing_loopback();
        let mut reach = anima_hub::source_reach(vec![projects::intake()], loopback.clone())
            .expect("the source registry");
        reach.attempts = Attempts::new(every, INSTALLED_PAGE_WAIT);
        reach.transport =
            Transport::to_stub(stub.base.clone(), loopback).expect("the stub transport");
        (
            Self::serve(pool, Some(reach), Arc::new(SystemClock)).await,
            stub,
        )
    }

    async fn serve(pool: PgPool, sources: Option<Reach>, clock: Arc<dyn Clock>) -> Self {
        let vault_key = vault_key();
        let vault = Vault::from_key_file(vault_key.path()).expect("the vault");
        let mut dependencies = dependencies(&pool, vault, sources, clock).await;
        let clock = dependencies.clock.clone();
        let listen_on: SocketAddr = "127.0.0.1:0".parse().expect("an address");
        let listening = listen::listen(listen_on, None, clock.clone())
            .await
            .expect("the hub listens");
        let addr = listening.local_addr().expect("the bound address");
        Arc::get_mut(&mut dependencies.config)
            .expect("unshared configuration")
            .public_origin = format!("http://{addr}");
        let live = dependencies.live.clone();
        let edge = access::Edge::new(pool.clone(), dependencies.bus.clone(), clock.clone());
        let app = all_routes(dependencies, edge.clone());
        let shutdown = Shutdown {
            db: pool.clone(),
            live,
            clock,
            drain_limit: DRAIN_LIMIT,
        };
        let (stop, stopped) = oneshot::channel::<()>();
        tokio::spawn(serve_until(
            listening.admitting(edge),
            app,
            shutdown,
            async move {
                let _ = stopped.await;
            },
        ));
        Self {
            origin: format!("http://{addr}"),
            stop: Some(stop),
        }
    }

    pub fn anima(&self) -> Anima {
        Anima::new().with("ANIMA_HUB", &self.origin)
    }

    pub async fn graphql(&self, token: Option<&str>, query: &str, variables: Value) -> Value {
        let mut request = reqwest::Client::new()
            .post(format!("{}/graphql", self.origin))
            .header("content-type", "application/json")
            .body(json!({ "query": query, "variables": variables }).to_string());
        if let Some(token) = token {
            request = request.header("authorization", format!("Bearer {token}"));
        }
        let response = request.send().await.expect("the hub answers");
        let text = response.text().await.expect("an answer body");
        serde_json::from_str(&text).unwrap_or_else(|_| panic!("not JSON: {text}"))
    }

    pub async fn data(&self, token: &str, query: &str, variables: Value) -> Value {
        let answer = self.graphql(Some(token), query, variables).await;
        assert!(answer.get("errors").is_none(), "{answer}");
        answer["data"].clone()
    }

    pub async fn login_token(&self) -> String {
        let query = "mutation($input: LoginInput!) { login(input: $input) { token } }";
        let input = json!({ "input": { "username": USERNAME, "password": PASSWORD } });
        let answer = self.graphql(None, query, input).await;
        answer["data"]["login"]["token"]
            .as_str()
            .unwrap_or_else(|| panic!("login failed: {answer}"))
            .to_owned()
    }
}
