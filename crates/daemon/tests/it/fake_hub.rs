use std::collections::VecDeque;
use std::path::Path;
use std::sync::{Arc, Mutex};

use axum::Router;
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse as _, Response};
use axum::routing::post;
use daemon_core::wire::RefusalCode;
use reqwest::Url;
use tokio::net::TcpListener;
#[cfg(unix)]
use tokio::net::UnixListener;
#[cfg(windows)]
#[path = "fake_hub/windows.rs"]
mod windows;
#[cfg(windows)]
use windows::UnixListener;

#[derive(Clone)]
pub enum Reply {
    Status(u16, String),
    Redirect(String),
}

impl Reply {
    pub fn no_content() -> Self {
        Self::Status(204, String::new())
    }

    pub fn refuse(code: RefusalCode) -> Self {
        Self::Status(code.status(), format!(r#"{{"error":"{}"}}"#, code.as_str()))
    }

    pub fn json(status: u16, body: &str) -> Self {
        Self::Status(status, body.to_owned())
    }
}

#[derive(Clone)]
#[cfg_attr(not(unix), expect(dead_code, reason = "read only by the unix tests"))]
pub struct Seen {
    pub route: &'static str,
    pub bearer: Option<String>,
    pub estimate: bool,
    pub cookie: bool,
    pub body: serde_json::Value,
}

#[derive(Default)]
struct Script {
    push: VecDeque<Reply>,
    renew: VecDeque<Reply>,
    enrol: VecDeque<Reply>,
    claim: VecDeque<Reply>,
    report: VecDeque<Reply>,
    key: VecDeque<Reply>,
    permit: VecDeque<Reply>,
    seen: Vec<Seen>,
}

pub struct FakeHub {
    pub url: Url,
    script: Arc<Mutex<Script>>,
}

type Shared = Arc<Mutex<Script>>;

fn routes(script: Shared) -> Router {
    Router::new()
        .route("/daemon/v1/push", post(|s, h, b| answer("push", s, h, b)))
        .route("/daemon/v1/renew", post(|s, h, b| answer("renew", s, h, b)))
        .route("/daemon/v1/enrol", post(|s, h, b| answer("enrol", s, h, b)))
        .route("/work/v1/claim", post(|s, h, b| answer("claim", s, h, b)))
        .route("/work/v1/report", post(|s, h, b| answer("report", s, h, b)))
        .route(
            "/work/v1/model-permit",
            post(|s, h, b| answer("permit", s, h, b)),
        )
        .route(
            "/daemon/v1/device-key",
            post(|s, h, b| answer("device-key", s, h, b)),
        )
        .with_state(script)
}

impl FakeHub {
    pub async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("a port");
        Self::serve(listener)
    }

    pub fn serve(listener: TcpListener) -> Self {
        let script = Shared::default();
        let app = routes(script.clone());
        let url =
            Url::parse(&format!("http://{}", listener.local_addr().expect("addr"))).expect("a URL");
        tokio::spawn(async move { axum::serve(listener, app).await.ok() });
        Self { url, script }
    }

    /// Its `url` names no listener.
    pub fn behind_socket(socket: &Path) -> Self {
        let script = Shared::default();
        let app = routes(script.clone());
        let listener = UnixListener::bind(socket).expect("a socket");
        tokio::spawn(async move { axum::serve(listener, app).await.ok() });
        let url = Url::parse("http://127.0.0.1:9/").expect("a URL");
        Self { url, script }
    }

    pub fn queue_push(&self, replies: impl IntoIterator<Item = Reply>) {
        self.script.lock().expect("lock").push.extend(replies);
    }

    #[cfg_attr(
        not(target_os = "linux"),
        expect(dead_code, reason = "read only by the Linux-only tests")
    )]
    pub fn queue_renew(&self, reply: Reply) {
        self.script.lock().expect("lock").renew.push_back(reply);
    }

    #[cfg_attr(
        not(target_os = "linux"),
        expect(dead_code, reason = "read only by the Linux-only tests")
    )]
    pub fn queue_enrol(&self, reply: Reply) {
        self.script.lock().expect("lock").enrol.push_back(reply);
    }

    #[cfg_attr(
        not(target_os = "linux"),
        expect(dead_code, reason = "read only by the Linux-only tests")
    )]
    pub fn queue_key(&self, reply: Reply) {
        self.script.lock().expect("lock").key.push_back(reply);
    }

    #[cfg_attr(not(unix), expect(dead_code, reason = "model work is unix only"))]
    pub fn queue_claim(&self, reply: Reply) {
        self.script.lock().expect("lock").claim.push_back(reply);
    }

    #[cfg_attr(
        not(target_os = "linux"),
        expect(dead_code, reason = "read only by the Linux-only tests")
    )]
    pub fn queue_permit(&self, reply: Reply) {
        self.script.lock().expect("lock").permit.push_back(reply);
    }

    pub fn seen(&self, route: &str) -> Vec<Seen> {
        let script = self.script.lock().expect("lock");
        script
            .seen
            .iter()
            .filter(|seen| seen.route == route)
            .cloned()
            .collect()
    }
}

#[expect(clippy::unused_async, reason = "axum handlers are async functions")]
async fn answer(
    route: &'static str,
    State(script): State<Shared>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let mut script = script.lock().expect("lock");
    script.seen.push(Seen {
        route,
        bearer: headers
            .get(header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .map(str::to_owned),
        estimate: headers.get("x-anima-estimate").is_some_and(|v| v == "1"),
        cookie: headers.contains_key(header::COOKIE),
        body: serde_json::from_slice(&body).unwrap_or(serde_json::Value::Null),
    });
    let queue = match route {
        "push" => &mut script.push,
        "renew" => &mut script.renew,
        "claim" => &mut script.claim,
        "report" => &mut script.report,
        "device-key" => &mut script.key,
        "permit" => &mut script.permit,
        _ => &mut script.enrol,
    };
    let reply = queue.pop_front().unwrap_or_else(|| {
        if route == "push" || route == "claim" {
            Reply::no_content()
        } else if route == "report" {
            Reply::json(
                200,
                r#"{"lease":{"until":"2026-11-20T10:01:30Z"},"stop":null}"#,
            )
        } else {
            Reply::refuse(RefusalCode::Unavailable)
        }
    });
    match reply {
        Reply::Status(status, text) => {
            let status = StatusCode::from_u16(status).expect("a status");
            (
                status,
                [
                    (header::CONTENT_TYPE, "application/json"),
                    // Lets the tests check that no cookie comes back.
                    (header::SET_COOKIE, "session=abc"),
                ],
                text,
            )
                .into_response()
        }
        Reply::Redirect(to) => (StatusCode::FOUND, [(header::LOCATION, to)]).into_response(),
    }
}
