//! The model providers of the person (MGW-016 to MGW-022), with a provider played by
//! [`Provider`]. No test reaches a real one.

mod relay;
mod yard;

use std::sync::{Arc, Mutex};

use anima_hub::{
    fleet::{
        cloud_servers::providers::{Answer, Call, Caller, Unreachable},
        events::{Bus, process_log},
        model_gateway::provider,
    },
    schema::Dependencies,
};
use async_trait::async_trait;
use axum::{body::Body, http::Request};
use chrono::{DateTime, TimeDelta, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::{
    hub::{Hub, dependencies, start},
    link::control::{code, signed_in_hub, written},
    logs::Capture,
    totp::enrol,
};

const KEY: &str = "sk-only-for-this-test";
const WRONG: &str = "sk-wrong-for-this-test";
const CONNECT: &str = "mutation($i: ConnectModelUpstreamInput!) { connectModelUpstream(input: $i) \
    { name kind place models } }";
const OFFER: &str = "mutation($n: String!, $m: [String!]!) { \
    setModelUpstreamModels(name: $n, models: $m) { models } }";
const DISCONNECT: &str = "mutation($n: String!) { disconnectModelUpstream(name: $n) }";
const CATALOGUE: &str =
    "query($n: String!, $s: String! = \"\") { modelUpstreamCatalogue(name: $n, search: $s) }";
const LIST: &str = "{ modelUpstreams { name kind place models } }";

/// Lists two models for [`KEY`] and refuses each other key. Keeps the addresses that came.
#[derive(Default)]
struct Provider(Mutex<Vec<String>>);

#[async_trait]
impl Caller for Provider {
    async fn send(&self, call: Call) -> Result<Answer, Unreachable> {
        assert!(!call.own_address, "only a public address may be reached");
        let wanted = format!("Bearer {KEY}");
        let signed = (call.headers.iter())
            .any(|(name, value)| *name == "authorization" && value.as_str() == wanted);
        self.0.lock().unwrap().push(call.url);
        let (status, body) = if signed {
            (200, r#"{"data":[{"id":"org/Big-Coder"},{"id":"small"}]}"#)
        } else {
            (401, r#"{"error":"words of the provider"}"#)
        };
        Ok(Answer {
            status,
            body: body.as_bytes().to_vec(),
        })
    }

    fn now(&self) -> DateTime<Utc> {
        start()
    }
}

/// A hub whose tests reach no provider of models.
pub struct NoProvider;

#[async_trait]
impl provider::Provider for NoProvider {
    async fn open(&self, _: Call) -> Result<provider::Opened, Unreachable> {
        Err(Unreachable)
    }
}

struct Yard {
    hub: Hub,
    token: String,
    provider: Arc<Provider>,
}

impl Yard {
    async fn new(pool: &PgPool) -> Self {
        let provider = Arc::new(Provider::default());
        let secret = enrol(pool).await;
        let clock = Arc::new(anima_hub::clock::FixedClock(start()));
        let parts = Dependencies {
            cloud_caller: provider.clone(),
            ..dependencies(pool, clock, Bus::new(16))
        };
        let (hub, token) = signed_in_hub(pool, parts, &secret).await;
        Self {
            hub,
            token,
            provider,
        }
    }

    async fn ask(&self, query: &str, variables: Value) -> Value {
        self.hub.post(Some(&self.token), query, variables).await
    }

    async fn connect(&self, change: Value) -> Value {
        self.ask(CONNECT, json!({ "i": input(&change) })).await
    }

    /// As a program that says so, with the sign-in of the person.
    async fn ask_as_agent(&self, query: &str, variables: &Value) -> Value {
        let body = json!({ "query": query, "variables": variables }).to_string();
        let declared = Request::post("/graphql")
            .header("content-type", "application/json")
            .header("authorization", format!("Bearer {}", self.token))
            .header("anima-actor", "agent")
            .body(Body::from(body))
            .unwrap();
        let (_, answer) = self.hub.send(declared).await;
        serde_json::from_str(&answer).unwrap()
    }

    async fn key(&self) -> String {
        let query = "mutation($input: ApiKeyInput!) { createApiKey(input: $input) { secret } }";
        let input = json!({
            "name": "agent", "scope": "WRITE", "madeFor": "USER", "permissions": [],
            "expiresAt": start() + TimeDelta::days(30),
        });
        let made = self.ask(query, json!({ "input": input })).await;
        let secret = &made["data"]["createApiKey"]["secret"];
        secret.as_str().expect("a key").to_owned()
    }
}

/// A connection that the hub takes, with `change` put over it.
fn input(change: &Value) -> Value {
    let mut input = json!({
        "name": "example", "kind": "OPENAI_COMPATIBLE", "place": "https://api.example.com/v1",
        "key": KEY, "agreed": true,
    });
    for (field, value) in change.as_object().unwrap() {
        input[field] = value.clone();
    }
    input
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn mgw_018_a_key_is_checked_then_kept_only_in_the_vault(pool: PgPool) {
    let capture = Capture::default();
    let writer = capture.clone();
    let subscriber = process_log::subscriber("debug", move || writer.clone()).unwrap();
    let _default = tracing::subscriber::set_default(subscriber);
    tracing::callsite::rebuild_interest_cache();
    let yard = Yard::new(&pool).await;

    let wrong = yard.connect(json!({ "key": WRONG })).await;
    assert_eq!(code(&wrong), "VALIDATION", "{wrong}");
    assert!(!wrong.to_string().contains("words of"), "{wrong}");
    let none = yard.ask(LIST, json!({})).await;
    assert_eq!(none["data"]["modelUpstreams"], json!([]), "{none}");

    let made = yard.connect(json!({})).await;
    let shown = json!({
        "name": "example", "kind": "OPENAI_COMPATIBLE",
        "place": "https://api.example.com/v1/", "models": [],
    });
    assert_eq!(made["data"]["connectModelUpstream"], shown, "{made}");
    let twice = yard.connect(json!({})).await;
    assert_eq!(code(&twice), "CONFLICT", "{twice}");

    for text in [written(&pool).await, capture.text()] {
        assert!(!text.contains(KEY) && !text.contains(WRONG), "{text}");
    }
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn mgw_022_nothing_is_sent_before_the_person_agrees(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    for change in [
        json!({ "agreed": false }),
        json!({ "name": "Not/a name" }),
        json!({ "key": "two words" }),
        json!({ "place": "http://api.example.com/v1" }),
        json!({ "kind": "BEDROCK", "place": "us-east-1.evil.example/" }),
    ] {
        let refused = yard.connect(change).await;
        assert_eq!(code(&refused), "VALIDATION", "{refused}");
    }
    assert!(yard.provider.0.lock().unwrap().is_empty());
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn mgw_007_the_person_chooses_the_models_that_programs_see(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    yard.connect(json!({})).await;
    let found = json!({ "n": "example", "s": "coder" });
    let found = yard.ask(CATALOGUE, found).await;
    let names = &found["data"]["modelUpstreamCatalogue"];
    assert_eq!(names, &json!(["org/Big-Coder"]), "{found}");

    let chosen = json!({ "n": "example", "m": ["small", "org/Big-Coder", "small"] });
    yard.ask(OFFER, chosen).await;
    let listed = yard.ask(LIST, json!({})).await;
    let models = &listed["data"]["modelUpstreams"][0]["models"];
    assert_eq!(models, &json!(["org/Big-Coder", "small"]), "{listed}");

    let spaced = json!({ "n": "example", "m": ["two words"] });
    let refused = yard.ask(OFFER, spaced).await;
    assert_eq!(code(&refused), "VALIDATION", "{refused}");

    let gone = yard.ask(DISCONNECT, json!({ "n": "example" })).await;
    assert_eq!(gone["data"]["disconnectModelUpstream"], "example", "{gone}");
    let unknown = yard.ask(DISCONNECT, json!({ "n": "example" })).await;
    assert_eq!(code(&unknown), "NOT_FOUND", "{unknown}");
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn mgw_019_foundry_is_connected_with_no_question_to_the_provider(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    let foundry = json!({ "kind": "FOUNDRY", "place": "my-team" });
    let made = yard.connect(foundry).await;
    let place = &made["data"]["connectModelUpstream"]["place"];
    assert_eq!(place, "my-team", "{made}");
    assert!(yard.provider.0.lock().unwrap().is_empty());
}

#[sqlx::test(migrator = "anima_hub::MIGRATIONS")]
async fn d_23_a_key_or_an_agent_reads_the_providers_and_decides_nothing(pool: PgPool) {
    let yard = Yard::new(&pool).await;
    yard.connect(json!({})).await;
    let key = yard.key().await;
    let read = yard.hub.post(Some(&key), LIST, json!({})).await;
    let name = &read["data"]["modelUpstreams"][0]["name"];
    assert_eq!(name, "example", "{read}");

    let asked = yard.provider.0.lock().unwrap().len();
    for (query, variables) in [
        (CONNECT, json!({ "i": input(&json!({ "name": "other" })) })),
        (OFFER, json!({ "n": "example", "m": ["small"] })),
        (DISCONNECT, json!({ "n": "example" })),
        (CATALOGUE, json!({ "n": "example" })),
    ] {
        let refused = yard.hub.post(Some(&key), query, variables.clone()).await;
        assert_eq!(code(&refused), "FORBIDDEN", "{refused}");
        let declared = yard.ask_as_agent(query, &variables).await;
        assert_eq!(code(&declared), "FORBIDDEN", "{declared}");
    }
    assert_eq!(yard.provider.0.lock().unwrap().len(), asked);
}
