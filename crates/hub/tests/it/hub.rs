use std::{
    collections::BTreeMap,
    io::Write as _,
    net::SocketAddr,
    sync::{Arc, OnceLock},
};

use base64::{Engine as _, engine::general_purpose::STANDARD};

use anima_hub::{
    clock::{Clock, FixedClock},
    config::{self, Releases},
    fleet::{
        access::{self, Password},
        builds::{self, Bucket},
        credentials::Vault,
        events::Bus,
        metrics::Feed,
        sessions::Live,
        targets::AddressPolicy,
    },
    ids::DeviceId,
    router,
    schema::{Dependencies, build_schema},
};
use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
};
use chrono::{DateTime, TimeZone, Utc};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt;

pub const USERNAME: &str = "operator";
pub const PASSWORD: &str = "correct horse battery staple";
pub const CLIENT: &str = "100.64.0.7";

/// A credential stored for the device is bound to this host (SEC-011).
pub async fn host_of(pool: &PgPool, device: DeviceId) -> String {
    sqlx::query_scalar("select host from devices.devices where id = $1")
        .bind(device)
        .fetch_one(pool)
        .await
        .unwrap()
}

pub fn start() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2030, 5, 5, 12, 0, 0).unwrap()
}

pub struct Hub {
    router: Router,
    pub bus: Bus,
    client: &'static str,
}

impl Hub {
    pub fn new(pool: &PgPool, now: DateTime<Utc>) -> Self {
        Self::from_client(pool, now, CLIENT)
    }

    pub fn from_client(pool: &PgPool, now: DateTime<Utc>, client: &'static str) -> Self {
        let clock: Arc<dyn Clock> = Arc::new(FixedClock(now));
        let bus = Bus::new(16);
        let schema = build_schema(dependencies(pool, clock.clone(), bus.clone()));
        Self {
            router: router(schema, pool.clone(), clock),
            bus,
            client,
        }
    }

    /// A hub that opened no release bucket (BLD-045, PRO-037).
    pub fn not_publishing(pool: &PgPool, now: DateTime<Utc>) -> Self {
        let clock: Arc<dyn Clock> = Arc::new(FixedClock(now));
        let mut parts = dependencies(pool, clock, Bus::new(16));
        parts.bucket = None;
        Self::serving(pool, parts)
    }

    pub fn serving(pool: &PgPool, dependencies: Dependencies) -> Self {
        let (clock, bus) = (dependencies.clock.clone(), dependencies.bus.clone());
        Self {
            router: router(build_schema(dependencies), pool.clone(), clock),
            bus,
            client: CLIENT,
        }
    }

    pub fn from(&self, client: &'static str) -> Self {
        Self {
            router: self.router.clone(),
            bus: self.bus.clone(),
            client,
        }
    }

    /// The routes of the hub, for a server on a real port.
    pub fn app(&self) -> Router {
        self.router.clone()
    }

    pub async fn send(&self, request: Request<Body>) -> (StatusCode, String) {
        let mut request = request;
        let peer: SocketAddr = format!("{}:50000", self.client).parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        // Boxed: the router future of the whole schema is too large for the stack of a test thread.
        let response = Box::pin(self.router.clone().oneshot(request))
            .await
            .unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    pub async fn post_text(&self, token: Option<&str>, query: &str, variables: Value) -> String {
        let body = json!({ "query": query, "variables": variables }).to_string();
        let mut request =
            Request::post("/graphql").header(header::CONTENT_TYPE, "application/json");
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let (status, text) = self.send(request.body(Body::from(body)).unwrap()).await;
        assert!(status.is_success(), "{status} {text}");
        text
    }

    pub async fn post_with_headers(
        &self,
        token: Option<&str>,
        query: &str,
        variables: Value,
    ) -> (header::HeaderMap, Value) {
        let body = json!({ "query": query, "variables": variables }).to_string();
        let mut request =
            Request::post("/graphql").header(header::CONTENT_TYPE, "application/json");
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let mut request = request.body(Body::from(body)).unwrap();
        let peer: SocketAddr = format!("{}:50000", self.client).parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        let response = self.router.clone().oneshot(request).await.unwrap();
        let headers = response.headers().clone();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (headers, serde_json::from_slice(&bytes).unwrap())
    }

    pub async fn post(&self, token: Option<&str>, query: &str, variables: Value) -> Value {
        serde_json::from_str(&self.post_text(token, query, variables).await).unwrap()
    }

    pub async fn login(&self, username: &str, password: &str) -> Value {
        let query = "mutation($input: LoginInput!) { \
            login(input: $input) { token expiresAt operator { id username totpEnabled } } }";
        let input = json!({ "input": { "username": username, "password": password } });
        self.post(None, query, input).await
    }

    pub async fn token(&self) -> String {
        let response = self.login(USERNAME, PASSWORD).await;
        response["data"]["login"]["token"]
            .as_str()
            .unwrap_or_else(|| panic!("login failed: {response}"))
            .to_owned()
    }
}

/// A vault over a throwaway key in a temporary file (SEC-004).
pub fn test_vault() -> Vault {
    let mut key_file = tempfile::NamedTempFile::new().unwrap();
    writeln!(key_file, "{}", STANDARD.encode([7_u8; 32])).unwrap();
    Vault::from_key_file(key_file.path()).unwrap()
}

/// A throwaway bucket that answers nothing (PRO-037); made once, as key password hashing is slow.
pub fn test_bucket() -> Arc<Bucket> {
    static BUCKET: OnceLock<Arc<Bucket>> = OnceLock::new();
    BUCKET
        .get_or_init(|| {
            const PASSWORD: &str = "a throwaway key password";
            let folder = tempfile::tempdir().unwrap();
            let path = |name: &str| folder.path().join(name);
            std::fs::write(path("id"), "AKIDTESTHUB\n").unwrap();
            std::fs::write(path("secret"), "test-hub-secret-only").unwrap();
            let pair =
                minisign::KeyPair::generate_encrypted_keypair(Some(PASSWORD.to_owned())).unwrap();
            let secret = STANDARD.encode(pair.sk.to_box(None).unwrap().into_string());
            std::fs::write(path("updater_key"), secret).unwrap();
            std::fs::write(path("updater_key_password"), PASSWORD).unwrap();
            let releases = Releases {
                endpoint: "http://127.0.0.1:9".to_owned(),
                bucket: "anima-releases-test".to_owned(),
                public_base: "http://127.0.0.1:9".to_owned(),
                access_key_id_file: path("id"),
                secret_access_key_file: path("secret"),
                updater_public_key: Some(STANDARD.encode(pair.pk.to_box().unwrap().into_string())),
                updater_key_file: path("updater_key"),
                updater_key_password_file: path("updater_key_password"),
            };
            Arc::new(builds::open_bucket(&releases).unwrap().unwrap())
        })
        .clone()
}

pub fn dependencies(pool: &PgPool, clock: Arc<dyn Clock>, bus: Bus) -> Dependencies {
    Dependencies {
        cloud_caller: Arc::new(crate::cloud_servers::NoCloud),
        model_provider: Arc::new(crate::model_gateway::NoProvider),
        computer_claims: anima_hub::fleet::link::ComputerClaims::default(),
        workstream_forge: Arc::new(anima_hub::work::workstreams::facts::Github),
        config: Arc::new(config::from_env(&BTreeMap::new()).unwrap()),
        clock,
        pool: pool.clone(),
        bus,
        vault: test_vault(),
        live: Live::default(),
        policy: AddressPolicy::default(),
        metrics_feed: Feed::new(),
        build_updates: anima_hub::fleet::builds::Updates::new(),
        bucket: Some(test_bucket()),
        vpn_feed: anima_hub::fleet::vpn::Feed::new(),
        vpn_broker: None,
        sources: anima_hub::source_reach(Vec::new(), AddressPolicy::default()).unwrap(),
        files: anima_hub::engine::files::Store::off(),
        reminders: anima_hub::engine::reminders::Live::default(),
        runner: anima_hub::fleet::bots::runner::channel::Link::reported(
            anima_hub::fleet::bots::runner::channel::Limits {
                memory_mib: 4096,
                processors: 2.0,
                host_memory_mib: 16_384,
                host_processors: 4,
                free_disk_mib: 10_000,
            },
            2,
        ),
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

/// K1 describes this SDL (CON-002); it needs no database, so the pool never connects.
pub fn hub_sdl() -> String {
    let pool = PgPool::connect_lazy("postgres://unused@127.0.0.1:1/none").unwrap();
    let clock: Arc<dyn Clock> = Arc::new(FixedClock(start()));
    build_schema(dependencies(&pool, clock, Bus::new(1))).sdl()
}

/// Confirms the terms of each agent program on the hub and on each device of `pool` (THR-233),
/// for a test that starts threads and is not about the confirmation.
pub async fn confirm_agent_terms(pool: &PgPool) {
    sqlx::query(
        "INSERT INTO agent_threads.terms_confirmations (device_id, program, revision, confirmed_at) \
         SELECT place.id, row.program, row.revision, now() \
         FROM (SELECT id FROM devices.devices UNION ALL SELECT null) AS place, \
              (VALUES ('claude_code', '2026-11-29/restricted/documented'), \
                      ('codex', '2026-11-29/restricted/documented'), \
                      ('grok', '2026-11-29/allowed/not_used'), \
                      ('copilot', '2027-01-01/unclear/not_used'), \
                      ('opencode', '2027-01-01/allowed/not_used')) AS row (program, revision) \
         ON CONFLICT DO NOTHING",
    )
    .execute(pool)
    .await
    .unwrap();
}

/// Sets the switch of Code (EXT-021), which a new hub has off.
pub async fn set_code(pool: &PgPool, on: bool) {
    sqlx::query(
        "INSERT INTO extensions.switches (key, is_on, changed_at, changed_by) \
         VALUES ('code', $1, now(), 'test') ON CONFLICT (key) DO UPDATE SET is_on = $1",
    )
    .bind(on)
    .execute(pool)
    .await
    .unwrap();
}

pub async fn set_operator(pool: &PgPool) {
    access::set_operator(pool, USERNAME, Password::new(PASSWORD.to_owned()), start())
        .await
        .unwrap();
}

pub fn error(response: &Value) -> (String, String) {
    let errors = response["errors"]
        .as_array()
        .unwrap_or_else(|| panic!("no errors: {response}"));
    assert_eq!(errors.len(), 1, "{response}");
    let message = errors[0]["message"].as_str().unwrap().to_owned();
    let code = errors[0]["extensions"]["code"].as_str().unwrap().to_owned();
    (message, code)
}

pub fn unauthenticated() -> (String, String) {
    (
        "Sign in to continue.".to_owned(),
        "UNAUTHENTICATED".to_owned(),
    )
}

pub fn wrong_credentials() -> (String, String) {
    (
        "The username or password is wrong.".to_owned(),
        "UNAUTHENTICATED".to_owned(),
    )
}
