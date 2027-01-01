use std::sync::{Mutex, MutexGuard};

use anima_hub::fleet::cloud_servers::providers::{Answer, Call, Caller, Method, Unreachable};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::{Value, json};

use crate::hub::start;

pub const TOKEN: &str = "fake-token-of-a-test-account";
/// A second token of the same account at the provider.
pub const SECOND_TOKEN: &str = "fake-second-token-of-a-test-account";
const API: &str = "https://api.hetzner.cloud/v1/";
const HOST: &str = "https://releases.anima.ing/linux-x86_64/";
const SCRIPT: &str = "https://releases.anima.ing/install/0.8.42/anima-install.sh";
const INSTALL: &[u8] = include_bytes!("../../../src/fleet/cloud_servers/anima-install.sh");

/// For a hub whose test asks nothing of a provider.
pub struct NoCloud;

#[async_trait]
impl Caller for NoCloud {
    async fn send(&self, _: Call) -> Result<Answer, Unreachable> {
        Err(Unreachable)
    }

    fn now(&self) -> DateTime<Utc> {
        start()
    }
}

#[derive(Default)]
pub struct State {
    pub servers: Vec<Value>,
    pub orders: Vec<Value>,
    pub fault: Option<Fault>,
    pub hides_prices: bool,
    /// The provider refuses an order with this name.
    pub refuses: Option<&'static str>,
    /// The release has a newer install script than the hub.
    pub newer_script: bool,
}

/// What goes wrong at the provider.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// The account no longer takes the token.
    SignedOut,
    /// The order arrives and its answer does not.
    LosesAnswer,
    RefusesOrder,
    RefusesDelete,
}

/// One account at Hetzner Cloud, and the release host.
#[derive(Default)]
pub struct FakeCloud(Mutex<State>);

impl FakeCloud {
    pub fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap()
    }

    pub fn runs(&self) {
        for server in &mut self.state().servers {
            server["status"] = json!("running");
        }
    }

    fn api(&self, call: &Call, path: &str) -> Result<Answer, Unreachable> {
        let mut state = self.state();
        let bearers = [TOKEN, SECOND_TOKEN].map(|token| format!("Bearer {token}"));
        let signed = (call.headers.iter()).any(|(name, value)| {
            *name == "authorization" && bearers.iter().any(|one| one.as_str() == value.as_str())
        });
        if state.fault == Some(Fault::SignedOut) || !signed {
            return Ok(refusal(401, "unauthorized"));
        }
        let (kind, id) = path.split_once('/').unwrap_or((path, ""));
        Ok(match (call.method, kind, id) {
            (Method::Post, _, _) if state.fault == Some(Fault::RefusesOrder) => {
                refusal(422, "no such image")
            }
            (Method::Post, _, _) => {
                let order: Value = serde_json::from_slice(call.body.as_ref().unwrap()).unwrap();
                if state.refuses.is_some_and(|name| order["name"] == name) {
                    return Ok(refusal(422, "server limit reached"));
                }
                let id = 40 + state.orders.len();
                let made = server(id, order["name"].as_str().unwrap());
                state.orders.push(order);
                state.servers.push(made.clone());
                if state.fault == Some(Fault::LosesAnswer) {
                    return Err(Unreachable);
                }
                answer(201, &json!({ "server": made }))
            }
            (Method::Delete, _, _) if state.fault == Some(Fault::RefusesDelete) => {
                refusal(403, "protected")
            }
            (Method::Delete, _, id) => {
                state.servers.retain(|one| !has_id(one, id));
                answer(200, &json!({}))
            }
            (_, "servers", id) if !id.is_empty() => {
                match state.servers.iter().find(|one| has_id(one, id)) {
                    Some(server) => answer(200, &json!({ "server": server })),
                    None => refusal(404, "not found"),
                }
            }
            (_, kind, _) => {
                let kind = kind.split('?').next().unwrap();
                let rows = match kind {
                    "servers" => json!(state.servers),
                    "server_types" if !state.hides_prices => json!([server_type()]),
                    _ => json!([]),
                };
                let pages = json!({ "pagination": { "next_page": null } });
                answer(200, &json!({ kind: rows, "meta": pages }))
            }
        })
    }
}

#[async_trait]
impl Caller for FakeCloud {
    async fn send(&self, call: Call) -> Result<Answer, Unreachable> {
        if let Some(path) = call.url.strip_prefix(API) {
            return self.api(&call, path);
        }
        if call.url == SCRIPT {
            let newer = self.state().newer_script;
            let body = if newer { &b"echo newer"[..] } else { INSTALL }.to_vec();
            return Ok(Answer { status: 200, body });
        }
        let body = match call.url.strip_prefix(HOST) {
            Some("latest.json") => br#"{"version":"0.8.42"}"#.to_vec(),
            // A release of before the programs that host applications.
            Some(path) if path.contains("/hosting/") => {
                let body = Vec::new();
                return Ok(Answer { status: 404, body });
            }
            Some(path) if path.contains(".sig") => {
                include_bytes!("../../../src/fleet/cloud_servers/tests/record-0.8.42.json.sig")
                    .to_vec()
            }
            Some(path) if path.starts_with("0.8.42/") => {
                include_bytes!("../../../src/fleet/cloud_servers/tests/record-0.8.42.json").to_vec()
            }
            _ => return Err(Unreachable),
        };
        Ok(Answer { status: 200, body })
    }

    fn now(&self) -> DateTime<Utc> {
        start()
    }
}

pub fn server(id: usize, name: &str) -> Value {
    json!({
        "id": id, "name": name, "status": "initializing",
        "server_type": { "name": "cx23" }, "location": { "name": "fsn1" },
        "public_net": { "ipv4": { "ip": "192.0.2.7" } },
    })
}

/// 6.00 a month.
fn server_type() -> Value {
    json!({
        "name": "cx23", "description": "CX23", "cores": 2, "memory": 4.0, "disk": 40,
        "architecture": "x86", "locations": [{ "name": "fsn1", "deprecation": null }],
        "prices": [{ "location": "fsn1", "price_hourly": { "net": "0.0100" },
            "price_monthly": { "net": "6.0000" } }],
    })
}

fn answer(status: u16, body: &Value) -> Answer {
    Answer {
        status,
        body: body.to_string().into_bytes(),
    }
}

fn refusal(status: u16, message: &str) -> Answer {
    answer(
        status,
        &json!({ "error": { "code": "x", "message": message } }),
    )
}

fn has_id(server: &Value, id: &str) -> bool {
    server["id"].as_u64() == id.parse().ok()
}
