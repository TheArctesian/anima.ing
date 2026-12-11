//! The hub's routes with the daemon routes inside the request log and behind the permitted
//! networks, the composition the programme's `main.rs` handoff is to mount, at a clock the test
//! moves; and the requests an operator and a daemon send.

use std::{
    net::SocketAddr,
    sync::{Arc, Mutex},
};

use anima_hub::{
    clock::Clock,
    config::Config,
    fleet::{
        access,
        events::Bus,
        metrics::{Feed, daemon_router},
    },
    logged, router,
    schema::build_schema,
};
use axum::{
    Router,
    body::Body,
    extract::ConnectInfo,
    http::{Request, StatusCode, header},
    response::Response,
};
use chrono::{DateTime, DurationRound as _, TimeDelta, Utc};
use http_body_util::BodyExt as _;
use ipnet::IpNet;
use serde_json::{Value, json};
use sqlx::PgPool;
use tower::ServiceExt as _;

use super::signer::{self, Signer, Signers};
use crate::hub::{dependencies, set_operator, start};
use daemon_core::device_key::Proof;

pub const PVE_01: &str = "0190a000-0000-7000-8002-000000000001";
pub const DOCKER_HOST: &str = "0190a000-0000-7000-8002-000000000002";
/// Addresses inside the permitted networks, and one outside them.
pub const PERMITTED: &str = "100.64.0.7";
pub const NEIGHBOUR: &str = "100.64.0.8";
pub const OUTSIDE: &str = "192.0.2.9";

/// A clock the test sets.
pub struct SetClock(Mutex<DateTime<Utc>>);

impl SetClock {
    pub fn advance(&self, by: TimeDelta) {
        *self.0.lock().unwrap() += by;
    }
}

impl Clock for SetClock {
    fn now(&self) -> DateTime<Utc> {
        *self.0.lock().unwrap()
    }
}

/// The hub's routes with the daemon routes, composed as the `main.rs` handoff is to mount them.
pub fn app(pool: &PgPool, clock: Arc<dyn Clock>) -> Router {
    configured(pool, clock, None)
}

/// [`app`] with `config` in place of the default configuration.
fn configured(pool: &PgPool, clock: Arc<dyn Clock>, config: Option<Config>) -> Router {
    let bus = Bus::new(64);
    let mut parts = dependencies(pool, clock.clone(), bus.clone());
    parts.config = config.map_or(parts.config, Arc::new);
    let reads = parts.session_reads.clone();
    let schema = build_schema(parts);
    let daemon = daemon_router(
        (pool.clone(), bus.clone(), clock.clone()),
        Feed::new(),
        crate::hub::test_vault(),
    )
    .layer(axum::Extension(reads))
    .layer(axum::Extension(
        anima_hub::fleet::compute::policy::model_budget as anima_hub::work::jobs::ModelPolicy,
    ))
    .layer(axum::Extension(
        anima_hub::fleet::compute::copies::runtimes::note as anima_hub::work::jobs::ReportNote,
    ));
    let edge = access::Edge::new(pool.clone(), bus, clock.clone());
    router(schema, pool.clone(), clock)
        .merge(logged(daemon))
        .layer(access::permitted_networks_layer(edge))
}

fn served(pool: &PgPool, clock: Arc<dyn Clock>) -> Router {
    let bus = Bus::new(64);
    let edge = access::Edge::new(pool.clone(), bus.clone(), clock.clone());
    anima_hub::all_routes(dependencies(pool, clock, bus), edge)
}

/// The hub at `start()` with the fixture operator signed in.
#[derive(Clone)]
pub struct Daemons {
    router: Router,
    pub clock: Arc<SetClock>,
    pub operator: String,
    /// The device key of each token the harness gave out.
    pub signers: Signers,
}

impl Daemons {
    pub async fn new(pool: &PgPool) -> Self {
        Self::at(pool, start()).await
    }

    /// The hub with its clock at `now`. A push stores samples, whose partitions the database
    /// makes only near its own clock, so a push test starts at [`pushing_now`].
    pub async fn at(pool: &PgPool, now: DateTime<Utc>) -> Self {
        Self::routed(pool, now, app).await
    }

    /// The hub of `config` (for example a one-click hub), with its clock at `now`.
    pub async fn configured(pool: &PgPool, now: DateTime<Utc>, config: Config) -> Self {
        let mut daemons = Self::at(pool, now).await;
        daemons.router = configured(pool, daemons.clock.clone(), Some(config));
        daemons
    }

    /// The whole hub as `main.rs` serves it ([`anima_hub::all_routes`]), with its clock at `now`.
    pub async fn served(pool: &PgPool, now: DateTime<Utc>) -> Self {
        Self::routed(pool, now, served).await
    }

    async fn routed(
        pool: &PgPool,
        now: DateTime<Utc>,
        routes: fn(&PgPool, Arc<dyn Clock>) -> Router,
    ) -> Self {
        set_operator(pool).await;
        let networks: Vec<IpNet> = vec![
            "100.64.0.0/10".parse().unwrap(),
            "127.0.0.0/8".parse().unwrap(),
        ];
        access::permit_networks(pool, &networks).await.unwrap();
        let clock = Arc::new(SetClock(Mutex::new(now)));
        let mut daemons = Self {
            router: routes(pool, clock.clone()),
            clock,
            operator: String::new(),
            signers: Signers::default(),
        };
        daemons.operator = daemons.sign_in().await;
        daemons
    }

    #[cfg(unix)]
    pub fn with_artifact_storage(mut self, store: anima_hub::work::artifacts::Store) -> Self {
        self.router = self.router.layer(axum::Extension(store));
        self
    }

    /// Sends `request` from `from`, signed by the key of its bearer token as a daemon signs it
    /// (unless it is [`Unsigned`]); the whole answer, with its headers.
    pub async fn answer(&self, request: Request<Body>, from: &str) -> Response {
        let mut request = self.signers.sign(request, self.clock.now()).await;
        let peer: SocketAddr = format!("{from}:50000").parse().unwrap();
        request.extensions_mut().insert(ConnectInfo(peer));
        self.router.clone().oneshot(request).await.unwrap()
    }

    /// Sends `request` from `from` as [`Self::answer`] does; the status and the body text.
    pub async fn send(&self, request: Request<Body>, from: &str) -> (StatusCode, String) {
        let response = self.answer(request, from).await;
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8_lossy(&bytes).into_owned())
    }

    /// A GraphQL request with `token` as the bearer, from `PERMITTED`.
    pub async fn graphql(&self, token: Option<&str>, query: &str, variables: Value) -> Value {
        let body = json!({ "query": query, "variables": variables }).to_string();
        let mut request =
            Request::post("/graphql").header(header::CONTENT_TYPE, "application/json");
        if let Some(token) = token {
            request = request.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        let (status, text) = self
            .send(request.body(Body::from(body)).unwrap(), PERMITTED)
            .await;
        assert_eq!(status, StatusCode::OK, "{text}");
        serde_json::from_str(&text).unwrap()
    }

    /// A GraphQL request as the signed-in operator.
    pub async fn operate(&self, query: &str, variables: Value) -> Value {
        self.graphql(Some(&self.operator), query, variables).await
    }

    pub async fn sign_in(&self) -> String {
        let query = "mutation($input: LoginInput!) { login(input: $input) { token } }";
        let input = json!({ "input": { "username": crate::hub::USERNAME, "password": crate::hub::PASSWORD } });
        let response = self.graphql(None, query, input).await;
        response["data"]["login"]["token"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    /// The `enrolDaemon` answer for `device`.
    pub async fn enrol_daemon_response(&self, device: &str) -> Value {
        let query = "mutation($id: ID!) { enrolDaemon(deviceId: $id) { code expiresAt } }";
        self.operate(query, json!({ "id": device })).await
    }

    /// A new enrolment code for `device`.
    pub async fn code_for(&self, device: &str) -> String {
        let response = self.enrol_daemon_response(device).await;
        let code = response["data"]["enrolDaemon"]["code"].as_str();
        code.unwrap_or_else(|| panic!("{response}")).to_owned()
    }

    /// `POST /daemon/v1/enrol` with `body`, from `from`.
    pub async fn enrol_body(&self, body: impl Into<Body>, from: &str) -> (StatusCode, String) {
        let request = Request::post("/daemon/v1/enrol")
            .header(header::CONTENT_TYPE, "application/json")
            .body(body.into())
            .unwrap();
        self.send(request, from).await
    }

    /// `POST /daemon/v1/enrol` with `code` and a new device key, from `PERMITTED`; the harness
    /// keeps the key for the token of an accepted enrolment.
    pub async fn enrol(&self, code: &str) -> (StatusCode, String) {
        let (key, offer) = signer::offer(&Proof::Enrol { code });
        let body = json!({ "code": code, "key": offer }).to_string();
        let (status, text) = self.enrol_body(body, PERMITTED).await;
        if status == StatusCode::OK {
            let enrolled: Value = serde_json::from_str(&text).unwrap();
            let id = |name: &str| enrolled[name].as_str().unwrap().parse().unwrap();
            let signer = Signer {
                key,
                device: id("device"),
                hub: id("hub"),
            };
            self.signers
                .keep(enrolled["token"].as_str().unwrap(), signer);
        }
        (status, text)
    }

    /// The `Enrolled` answer to `code`, which must be accepted.
    pub async fn enrolled(&self, code: &str) -> Value {
        let (status, text) = self.enrol(code).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        serde_json::from_str(&text).unwrap()
    }

    /// A token of a fresh enrolment of `device`.
    pub async fn token_for(&self, device: &str) -> String {
        let code = self.code_for(device).await;
        self.enrolled(&code).await["token"]
            .as_str()
            .unwrap()
            .to_owned()
    }

    /// `POST /daemon/v1/renew` with `authorization` and `body`, from `from`.
    pub async fn renew_raw(
        &self,
        authorization: Option<&str>,
        body: impl Into<Body>,
        from: &str,
    ) -> (StatusCode, String) {
        let mut request =
            Request::post("/daemon/v1/renew").header(header::CONTENT_TYPE, "application/json");
        if let Some(value) = authorization {
            request = request.header(header::AUTHORIZATION, value);
        }
        self.send(request.body(body.into()).unwrap(), from).await
    }

    /// `POST /daemon/v1/renew` with `token` as the bearer and the body `{}`; the next token
    /// of an accepted renewal is signed by the key of `token`.
    pub async fn renew(&self, token: &str) -> (StatusCode, String) {
        let answer = self
            .renew_raw(Some(&format!("Bearer {token}")), "{}", PERMITTED)
            .await;
        let next = serde_json::from_str::<Value>(&answer.1)
            .ok()
            .and_then(|renewed| renewed["token"].as_str().map(str::to_owned));
        if let (Some(next), Some(signer)) = (next, self.signers.of(token)) {
            self.signers.keep(&next, signer);
        }
        answer
    }

    /// The token of a renewal with `token`, which must be accepted.
    pub async fn renewed(&self, token: &str) -> String {
        let (status, text) = self.renew(token).await;
        assert_eq!(status, StatusCode::OK, "{text}");
        let renewed: Value = serde_json::from_str(&text).unwrap();
        renewed["token"].as_str().unwrap().to_owned()
    }
}

impl Daemons {
    /// `POST /daemon/v1/push` with `authorization` and `body`, from `from`.
    pub async fn push_raw(
        &self,
        authorization: Option<&str>,
        body: impl Into<Body>,
        from: &str,
    ) -> (StatusCode, String) {
        let mut request =
            Request::post("/daemon/v1/push").header(header::CONTENT_TYPE, "application/json");
        if let Some(value) = authorization {
            request = request.header(header::AUTHORIZATION, value);
        }
        self.send(request.body(body.into()).unwrap(), from).await
    }

    /// `POST /daemon/v1/push` of `batch` with `token` as the bearer, from `PERMITTED`.
    pub async fn push(&self, token: &str, batch: &Value) -> (StatusCode, String) {
        let bearer = format!("Bearer {token}");
        self.push_raw(Some(&bearer), batch.to_string(), PERMITTED)
            .await
    }
}

/// The database's clock cut down to a multiple of 10 seconds, where a pushed point may end.
pub async fn pushing_now(pool: &PgPool) -> DateTime<Utc> {
    let now: DateTime<Utc> = sqlx::query_scalar("SELECT pg_catalog.now()")
        .fetch_one(pool)
        .await
        .unwrap();
    now.duration_trunc(TimeDelta::seconds(10)).unwrap()
}

/// A refusal body of K8 Section 6.
pub fn refusal(code: &str) -> String {
    format!(r#"{{"error":"{code}"}}"#)
}

/// The device's stored metrics source.
pub async fn source(pool: &PgPool, device: &str) -> String {
    sqlx::query_scalar("SELECT metrics_source FROM devices.devices WHERE id = $1::uuid")
        .bind(device)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The messages of the event log's metrics events with `severity`, oldest first.
pub async fn metrics_events(pool: &PgPool, severity: &str) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT message FROM events.event_log WHERE source = 'metrics' AND severity = $1 \
         ORDER BY at, message",
    )
    .bind(severity)
    .fetch_all(pool)
    .await
    .unwrap()
}

/// How many rows `table` of schema `metrics` holds for `device`.
pub async fn rows_of(pool: &PgPool, table: &str, device: &str) -> i64 {
    let sql = format!("SELECT count(*) FROM metrics.{table} WHERE device_id = $1::uuid");
    sqlx::query_scalar(&sql)
        .bind(device)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// An API key of `scope` (READ or WRITE) made for a script of the person, valid for 30 days
/// from `now` (TH208).
pub async fn api_key(daemons: &Daemons, scope: &str, now: DateTime<Utc>) -> String {
    let made = daemons
        .operate(
            "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }",
            json!({ "input": { "name": format!("sessions-{scope}"), "scope": scope,
                "madeFor": "USER", "expiresAt": now + TimeDelta::days(30) } }),
        )
        .await;
    made["data"]["createApiKey"]["secret"]
        .as_str()
        .unwrap_or_else(|| panic!("no key: {made}"))
        .to_owned()
}
