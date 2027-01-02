use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::extract::State;
use axum::http::{HeaderMap, header};
use axum::routing::{MethodRouter, post};
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde_json::{Value, json};
use tokio::net::TcpListener;

#[derive(Clone, Debug)]
pub struct Seen {
    pub operation: String,
    pub query: String,
    pub authorization: Option<String>,
    /// The `Anima-Actor` header, when the request declared itself (LOG-016).
    pub actor: Option<String>,
    /// The `Anima-Tool-Call` header, decoded (MCP-026).
    pub tool_call: Option<Value>,
    pub variables: Value,
}

#[derive(Default)]
struct Script {
    answers: HashMap<String, VecDeque<Value>>,
    device_answers: HashMap<(String, String), Value>,
    seen: Vec<Seen>,
}

type Shared = Arc<Mutex<Script>>;

pub struct FakeHub {
    pub origin: String,
    script: Shared,
}

impl FakeHub {
    pub async fn start() -> Self {
        Self::start_with(MethodRouter::new()).await
    }

    /// `socket` answers `GET /graphql` (a subscription).
    pub async fn start_with(socket: MethodRouter) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        let origin = format!("http://{}", listener.local_addr().expect("an address"));
        let script = Shared::default();
        let app = app(&script, socket);
        tokio::spawn(async move { axum::serve(listener, app).await.ok() });
        Self { origin, script }
    }

    /// The hub at the end of the private link that keeps its files in `link`.
    #[cfg(unix)]
    pub fn at_socket(link: &std::path::Path) -> Self {
        use std::os::unix::fs::DirBuilderExt as _;
        let mut folder = std::fs::DirBuilder::new();
        folder.recursive(true).mode(0o700).create(link).unwrap();
        let socket = link.join("link.sock");
        let listener = tokio::net::UnixListener::bind(&socket).expect("a socket");
        let script = Shared::default();
        let app =
            app(&script, MethodRouter::new()).route("/health", axum::routing::get(|| async {}));
        tokio::spawn(async move { axum::serve(listener, app).await.ok() });
        let origin = format!("unix:{}", socket.display());
        Self { origin, script }
    }

    pub fn answer(&self, operation: &str, body: Value) -> &Self {
        let mut script = self.script.lock().expect("script");
        script
            .answers
            .entry(operation.to_owned())
            .or_default()
            .push_back(body);
        self
    }

    /// Each answer is the operation, its one field and the value of the field.
    pub fn answer_fields<const N: usize>(&self, answers: [(&str, &str, Value); N]) {
        for (operation, field, value) in answers {
            self.answer(operation, data(serde_json::json!({ field: value })));
        }
    }

    /// Answer a read of this device even when several machines are queried together.
    pub fn answer_device(&self, operation: &str, id: &str, body: Value) {
        self.script
            .lock()
            .expect("script")
            .device_answers
            .insert((operation.to_owned(), id.to_owned()), body);
    }

    /// The variables of the first request of `operation`; null when none came.
    pub fn sent(&self, operation: &str) -> Value {
        self.seen()
            .into_iter()
            .find(|seen| seen.operation == operation)
            .map_or(Value::Null, |seen| seen.variables)
    }

    /// The operation of each request, in order.
    pub fn operations(&self) -> Vec<String> {
        self.seen().into_iter().map(|seen| seen.operation).collect()
    }

    pub fn seen(&self) -> Vec<Seen> {
        self.script.lock().expect("script").seen.clone()
    }
}

fn app(script: &Shared, socket: MethodRouter) -> Router {
    let graphql = post(answer).with_state(script.clone()).merge(socket);
    Router::new().route("/graphql", graphql)
}

pub fn data(data: Value) -> Value {
    Value::Object(serde_json::Map::from_iter([("data".to_owned(), data)]))
}

/// A GraphQL error with a K7 code.
pub fn refusal(code: &str, message: &str) -> Value {
    json!({ "data": null, "errors": [{ "message": message, "extensions": { "code": code } }] })
}

async fn answer(State(script): State<Shared>, headers: HeaderMap, body: String) -> String {
    let request: Value = serde_json::from_str(&body).expect("the request is JSON");
    let operation = request["operationName"]
        .as_str()
        .map_or_else(|| operation_of(&request["query"]), str::to_owned);
    let mut script = script.lock().expect("script");
    script.seen.push(Seen {
        operation: operation.clone(),
        query: request["query"].as_str().unwrap_or_default().to_owned(),
        authorization: headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned),
        actor: headers
            .get("anima-actor")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned),
        tool_call: headers.get("anima-tool-call").map(|value| {
            let text = URL_SAFE_NO_PAD.decode(value.as_bytes()).expect("base64url");
            serde_json::from_slice(&text).expect("JSON")
        }),
        variables: request["variables"].clone(),
    });
    let reply = request["variables"]["deviceId"]
        .as_str()
        .and_then(|id| {
            script
                .device_answers
                .get(&(operation.clone(), id.to_owned()))
                .cloned()
        })
        .or_else(|| match script.answers.get_mut(&operation) {
            Some(queue) if queue.len() > 1 => queue.pop_front(),
            Some(queue) => queue.front().cloned(),
            None => None,
        });
    reply
        .unwrap_or_else(|| refusal("INTERNAL", &format!("no answer for {operation}")))
        .to_string()
}

/// The name of a document sent without `operationName` (`anima api`).
fn operation_of(query: &Value) -> String {
    let text = query.as_str().unwrap_or_default();
    text.split_whitespace()
        .nth(1)
        .and_then(|word| word.split(['(', '{']).next())
        .unwrap_or_default()
        .to_owned()
}
