use std::{
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use anima_hub::fleet::cloud_servers::providers::{Answer, Call, Caller, Method, Unreachable};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde_json::{Value, json};
use tokio::sync::{RwLock, RwLockWriteGuard};

use crate::hub::start;

pub const TOKEN: &str = "cfut_fake-token-of-a-test-account";
pub const SECOND_TOKEN: &str = "cfut_fake-second-token-of-a-test";
pub const ZONE: &str = "0000000000000000000000000000000a";
const API: &str = "https://api.cloudflare.com/client/v4/";

/// What goes wrong at the provider.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    /// The token does not work any more.
    TokenEnded,
    /// The write arrives and its answer does not, nor any read after it.
    LosesAnswer,
    /// The write never arrives and nothing answers after it.
    LosesWrite,
    /// The token may read and not write.
    ReadsOnly,
    /// The refusal of a write repeats the token, across the end of what is kept of it.
    RepeatsToken,
}

pub struct State {
    pub records: Vec<Value>,
    /// Each write that arrived.
    pub writes: Vec<(Method, String, Value)>,
    pub fault: Option<Fault>,
    /// No read is answered.
    pub silent: bool,
    /// More domains than one page holds.
    pub more_domains: usize,
}

/// One account at Cloudflare with the domains `example.com` and `example.net`.
pub struct FakeCloudflare {
    state: Mutex<State>,
    /// Requests wait here while a test holds it.
    gate: RwLock<()>,
    /// How many requests came.
    came: AtomicUsize,
}

impl Default for FakeCloudflare {
    fn default() -> Self {
        let mail = record(1, ("MX", "example.com", "mail.example.org"));
        let photos = record(2, ("A", "photos.example.com", "198.51.100.7"));
        let state = State {
            records: vec![mail, photos],
            writes: Vec::new(),
            fault: None,
            silent: false,
            more_domains: 0,
        };
        Self {
            state: Mutex::new(state),
            gate: RwLock::default(),
            came: AtomicUsize::default(),
        }
    }
}

pub fn record(number: usize, (kind, name, value): (&str, &str, &str)) -> Value {
    json!({
        "id": format!("{number:032x}"), "type": kind, "name": name, "content": value,
        "ttl": 1, "proxied": false, "comment": null,
    })
}

fn answer(status: u16, body: &Value) -> Answer {
    let body = body.to_string().into_bytes();
    Answer { status, body }
}

fn refusal(status: u16, words: &str) -> Answer {
    let error = json!({ "code": 9109, "message": words });
    answer(
        status,
        &json!({ "success": false, "errors": [error], "result": null }),
    )
}

/// The page that the address asks for.
fn page(rows: &[Value], query: &str) -> Answer {
    let number = |name: &str| {
        let of = |pair: &str| pair.strip_prefix(name)?.strip_prefix('=')?.parse().ok();
        query.split('&').find_map(of).unwrap_or(1)
    };
    let (size, page): (usize, usize) = (number("per_page"), number("page"));
    let shown: Vec<&Value> = rows.iter().skip((page - 1) * size).take(size).collect();
    let pages = json!({ "page": page, "total_pages": rows.len().div_ceil(size) });
    answer(
        200,
        &json!({ "success": true, "result": shown, "result_info": pages }),
    )
}

impl FakeCloudflare {
    pub fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    /// No request is answered while the guard is there.
    pub async fn hold(&self) -> RwLockWriteGuard<'_, ()> {
        self.gate.write().await
    }

    pub fn requests(&self) -> usize {
        self.came.load(Ordering::SeqCst)
    }

    /// Waits for a request after the first `count`.
    pub async fn asked_after(&self, count: usize) {
        while self.requests() <= count {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    pub fn record_named(&self, name: &str) -> Option<Value> {
        let state = self.state();
        state
            .records
            .iter()
            .find(|one| one["name"] == name)
            .cloned()
    }
}

impl State {
    fn zones(&self) -> Vec<Value> {
        let zone = |id: String, name: String, status: &str| {
            json!({ "id": id, "name": name, "status": status, "paused": false,
                    "account": { "id": "1", "name": "Home account" } })
        };
        let mut zones = vec![
            zone(ZONE.to_owned(), "example.com".to_owned(), "active"),
            zone(format!("{:032x}", 11), "example.net".to_owned(), "pending"),
        ];
        zones.extend((0..self.more_domains).map(|number| {
            zone(
                format!("{:032x}", 100 + number),
                format!("d{number}.example"),
                "active",
            )
        }));
        zones
    }

    fn write(&mut self, call: &Call, id: &str) -> Result<Answer, Unreachable> {
        let sent: Value =
            (call.body.as_ref()).map_or(Value::Null, |body| serde_json::from_slice(body).unwrap());
        match self.fault {
            Some(Fault::RepeatsToken) => {
                let words = format!("{}{TOKEN}", "x".repeat(300 - TOKEN.len() / 2));
                return Ok(refusal(400, &words));
            }
            Some(Fault::ReadsOnly) => return Ok(refusal(403, "no permission")),
            Some(Fault::LosesWrite) => {
                self.silent = true;
                return Err(Unreachable);
            }
            _ => {}
        }
        self.writes.push((call.method, id.to_owned(), sent.clone()));
        let done = match call.method {
            Method::Post => {
                let mut made = sent;
                made["id"] = json!(format!("{:032x}", 1000 + self.writes.len()));
                self.records.push(made.clone());
                made
            }
            Method::Patch => {
                let row = self.records.iter_mut().find(|one| one["id"] == id);
                let Some(row) = row else {
                    return Ok(refusal(404, "not found"));
                };
                for (name, value) in sent.as_object().unwrap() {
                    row[name] = value.clone();
                }
                row.clone()
            }
            _ => {
                self.records.retain(|one| one["id"] != id);
                json!({ "id": id })
            }
        };
        if self.fault == Some(Fault::LosesAnswer) {
            self.silent = true;
            return Err(Unreachable);
        }
        Ok(answer(
            200,
            &json!({ "success": true, "errors": [], "result": done }),
        ))
    }
}

#[async_trait]
impl Caller for FakeCloudflare {
    async fn send(&self, call: Call) -> Result<Answer, Unreachable> {
        let path = call.url.strip_prefix(API).expect("only Cloudflare");
        self.came.fetch_add(1, Ordering::SeqCst);
        let _open = self.gate.read().await;
        let mut state = self.state();
        let bearers = [TOKEN, SECOND_TOKEN].map(|token| format!("Bearer {token}"));
        let signed = (call.headers.iter()).any(|(name, value)| {
            *name == "authorization" && bearers.iter().any(|one| one.as_str() == value.as_str())
        });
        if state.silent {
            return Err(Unreachable);
        }
        if state.fault == Some(Fault::TokenEnded) || !signed {
            return Ok(refusal(403, "Invalid access token"));
        }
        let (path, query) = path.split_once('?').unwrap_or((path, ""));
        let records = format!("zones/{ZONE}/dns_records");
        if call.method != Method::Get {
            let id = path.strip_prefix(&records).expect("a record of the domain");
            return state.write(&call, id.trim_start_matches('/'));
        }
        Ok(if path == "zones" {
            page(&state.zones(), query)
        } else if path == records {
            page(&state.records, query)
        } else {
            refusal(404, "not found")
        })
    }

    fn now(&self) -> DateTime<Utc> {
        start()
    }
}
