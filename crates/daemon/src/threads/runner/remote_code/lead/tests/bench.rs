//! A lead with its real broker, adapter, socket and delivery, and a hub that answers from a list.

use std::collections::VecDeque;
use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse as _, Response};
use serde_json::{Value, json};
use uuid::Uuid;

use super::super::Lead;
use crate::config::{Config, home::Home, origin::Origin};
use crate::remote_code::{
    Store, delivery::Delivery, launch::launch_fixture, wire::ClaimedLaunch, wire::ThreadTools,
};
use crate::threads::thread_mcp::{self, Broker};

pub(super) const ADAPTER: &str = "/opt/anima/anima-daemon";
/// How long the hub client waits here.
const LIMIT: Duration = Duration::from_secs(1);

pub(super) enum Reply {
    Json(u16, String),
    /// The hub took the call and says nothing.
    Silent,
}

#[derive(Default)]
struct Script {
    replies: VecDeque<Reply>,
    seen: Vec<String>,
    now: usize,
    most: usize,
}

#[derive(Clone, Default)]
pub(super) struct Hub(Arc<Mutex<Script>>);

impl Hub {
    pub(super) fn answers(&self, status: u16, body: impl Into<String>) {
        self.will(Reply::Json(status, body.into()));
    }

    pub(super) fn will(&self, reply: Reply) {
        self.0.lock().unwrap().replies.push_back(reply);
    }

    /// The bodies of the calls that came, as they were sent.
    pub(super) fn seen(&self) -> Vec<String> {
        self.0.lock().unwrap().seen.clone()
    }

    /// The most calls that were in progress at one time.
    pub(super) fn most(&self) -> usize {
        self.0.lock().unwrap().most
    }

    pub(super) async fn serve(self) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let app = axum::Router::new()
            .route("/work/v1/thread-tools", axum::routing::post(answer))
            .with_state(self);
        tokio::spawn(async move { axum::serve(listener, app).await });
        url
    }
}

async fn answer(State(hub): State<Hub>, body: String) -> Response {
    let reply = {
        let mut script = hub.0.lock().unwrap();
        script.seen.push(body);
        script.now += 1;
        script.most = script.most.max(script.now);
        script.replies.pop_front()
    };
    tokio::time::sleep(Duration::from_millis(50)).await;
    hub.0.lock().unwrap().now -= 1;
    match reply {
        Some(Reply::Json(status, body)) => {
            (StatusCode::from_u16(status).unwrap(), body).into_response()
        }
        Some(Reply::Silent) => std::future::pending().await,
        None => (StatusCode::OK, r#"{"content":"done","refused":false}"#).into_response(),
    }
}

pub(super) struct Bench {
    _dir: tempfile::TempDir,
    pub(super) home: Home,
    pub(super) config: Config,
    pub(super) threads: PathBuf,
    /// The runner UUID of the launch.
    pub(super) thread: Uuid,
    pub(super) lead: Lead,
    pub(super) hub: Hub,
    pub(super) url: String,
}

impl Bench {
    /// The launch of a lead.
    pub(super) async fn new() -> Self {
        Self::launched(Some(ThreadTools::Workstream)).await
    }

    pub(super) async fn launched(tools: Option<ThreadTools>) -> Self {
        let (dir, home, mut claim, device): (_, _, ClaimedLaunch, _) = launch_fixture();
        claim.parameters.tools = tools;
        let config = Config {
            hub: Origin::default_hub(),
            device,
            device_name: "fixture".to_owned(),
        };
        let saved = Store::at(&home).reserve((device, &config.hub), &claim);
        let thread = saved.unwrap().request().runner;
        let threads = home.dir().join("threads");
        std::fs::DirBuilder::new()
            .mode(0o700)
            .create(&threads)
            .unwrap();
        let lead = Lead {
            broker: Some(Broker::bind(&threads, &thread_mcp::LEAD).unwrap()),
            ..Lead::default()
        };
        let hub = Hub::default();
        let url = hub.clone().serve().await;
        Self {
            _dir: dir,
            home,
            config,
            threads,
            thread,
            lead,
            hub,
            url,
        }
    }

    /// The credential that a new Claude Code lead in `thread` gets, read from its configuration.
    pub(super) fn credential(&mut self, thread: Uuid) -> PathBuf {
        let config = self.lead.claude_config(thread, Path::new(ADAPTER)).unwrap();
        let config: Value = serde_json::from_slice(&std::fs::read(config).unwrap()).unwrap();
        credential_of(config["mcpServers"].as_object().unwrap())
    }

    /// The answers of the adapter with the credential at `path` to `requests`, while the runner
    /// sends each call on.
    pub(super) async fn ask(&mut self, path: &Path, requests: Vec<Value>) -> Vec<Value> {
        let adapter = adapt(path, requests);
        self.serve(adapter).await
    }

    /// Runs `work` while the runner sends each call on.
    pub(super) async fn serve<T>(&mut self, work: impl Future<Output = T>) -> T {
        tokio::pin!(work);
        loop {
            let request = tokio::select! {
                done = &mut work => return done,
                request = self.lead.broker.as_mut().unwrap().next() => request.unwrap(),
            };
            let (home, config, url) = (self.home.clone(), self.config.clone(), self.url.clone());
            self.lead.relay(request, delivery(home, config, url));
        }
    }
}

/// The way to the hub of the test, built away from the loop when the call has its turn, as the runner
/// does: a Mac needs half a second for it, and a loop that waits so long lets a sent call run out.
pub(super) async fn delivery(home: Home, config: Config, url: String) -> Option<Delivery> {
    let built = tokio::task::spawn_blocking(move || Delivery::at(&home, config, &url, LIMIT));
    Some(built.await.unwrap())
}

pub(super) fn credential_of(servers: &serde_json::Map<String, Value>) -> PathBuf {
    let (name, server) = servers.iter().next().unwrap();
    assert!(name.starts_with("anima_workstream_"));
    assert_eq!(server["command"], ADAPTER);
    assert!(server.get("env").is_none());
    let args = server["args"].as_array().unwrap();
    assert_eq!((args.len(), &args[0]), (2, &json!("local-thread-mcp")));
    PathBuf::from(args[1].as_str().unwrap())
}

/// The real adapter, away from the loop, with `requests` as the lines of the program.
pub(super) async fn adapt(path: &Path, requests: Vec<Value>) -> Vec<Value> {
    use std::fmt::Write as _;
    let path = path.to_owned();
    let mut input = String::new();
    for request in &requests {
        writeln!(input, "{request}").unwrap();
    }
    tokio::task::spawn_blocking(move || {
        let mut output = Vec::new();
        assert!(thread_mcp::serve(&path, input.as_bytes(), &mut output));
        output
            .split(|byte| *byte == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| serde_json::from_slice(line).unwrap())
            .collect()
    })
    .await
    .unwrap()
}

pub(super) fn list() -> Value {
    json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"})
}

pub(super) fn call(name: &str, arguments: &Value) -> Value {
    json!({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
        "params": {"name": name, "arguments": arguments}})
}

/// Writes `bytes` as a private file, as a program of the same user can.
pub(super) fn plant(path: &Path, bytes: &[u8]) {
    std::fs::write(path, bytes).unwrap();
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).unwrap();
}
