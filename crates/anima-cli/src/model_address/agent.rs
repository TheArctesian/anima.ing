//! Thread-private Messages adapter. Only the synthetic check may run before a
//! specific copy and server have demonstrated a structured tool call.
use super::{
    chat,
    command::inventory_directory,
    listener, peer,
    policy::{self, Endpoint, Refusal},
    route,
    upstream::Body,
    usage,
};
use crate::hub::{Hub, Origin};
use http_body_util::BodyExt as _;
use hyper::{Method, Request, Response, body::Incoming, server::conn::http1, service::service_fn};
use hyper_util::rt::{TokioIo, TokioTimer};
use serde_json::{Value, json};
use std::{convert::Infallible, net::Ipv4Addr, sync::Arc, time::Duration};
use subtle::ConstantTimeEq as _;
use tokio::{
    net::TcpListener,
    sync::{Mutex, Semaphore},
    task::JoinSet,
    time::timeout,
};
use uuid::Uuid;

struct Agent {
    hub: Arc<Hub>,
    model: String,
    pinned: Mutex<Option<(Uuid, Uuid)>>,
    requests: listener::requests::Requests,
    budget: Semaphore,
    port: u16,
    token: String,
}

fn tool_answer(reply: &Value) -> bool {
    let Some([call]) = reply["content"].as_array().map(Vec::as_slice) else {
        return false;
    };
    reply["stop_reason"] == "tool_use"
        && call["type"] == "tool_use"
        && call["id"].as_str().is_some_and(|id| !id.is_empty())
        && call["name"] == "record_number"
        && call["input"] == json!({"value":7})
}

impl Agent {
    async fn new(
        origin: Origin,
        model: String,
        port: u16,
        token: String,
    ) -> Result<Self, chat::ChatError> {
        Ok(Self {
            hub: Arc::new(chat::open(origin).await?),
            model,
            port,
            token,
            pinned: Mutex::new(None),
            requests: listener::requests::Requests::default(),
            budget: Semaphore::new(32 << 20),
        })
    }

    async fn send(
        &self,
        mut body: Value,
        pinned: Option<(Uuid, Uuid)>,
    ) -> Result<Response<Body>, Refusal> {
        body["model"] = json!(self.model);
        let Value::Object(body) = body else {
            return Err(Refusal::BODY_INVALID);
        };
        let directory = inventory_directory(None).ok_or(Refusal::NODE)?;
        let mut headers = chat::local_headers();
        headers.insert(
            "anthropic-version",
            hyper::header::HeaderValue::from_static("2023-06-01"),
        );
        route::submit(
            route::Source {
                hub: &self.hub,
                requests: &self.requests,
                pinned,
                progress: &|_| {},
                port: self.port,
                directory: &directory,
                usage: usage::Sink::Native(Arc::clone(&self.hub)),
            },
            Endpoint::Messages,
            &headers,
            body,
        )
        .await
    }

    async fn probe(&self) -> Result<(Uuid, Uuid), Refusal> {
        let reply=self.send(json!({
            "max_tokens":256,"stream":false,"temperature":0,
            "messages":[{"role":"user","content":"Call record_number exactly once with the integer 7. Do not reply in words."}],
            "tool_choice":{"type":"tool","name":"record_number"},
            "tools":[{"name":"record_number","description":"Record an integer","input_schema":{"type":"object","properties":{"value":{"type":"integer"}},"required":["value"]}}]
        }),None).await?;
        if !reply.status().is_success() {
            return Err(Refusal::UNSUPPORTED);
        }
        let pin = *reply
            .extensions()
            .get::<(Uuid, Uuid)>()
            .ok_or(Refusal::NODE)?;
        let mut body = reply.into_body();
        let mut bytes = Vec::new();
        while let Some(frame) = body.frame().await {
            if let Ok(chunk) = frame.map_err(|_| Refusal::NODE)?.into_data() {
                if bytes.len() + chunk.len() > 65536 {
                    return Err(Refusal::TOO_LARGE);
                }
                bytes.extend_from_slice(&chunk);
            }
        }
        let answer = serde_json::from_slice(&bytes).map_err(|_| Refusal::NODE)?;
        tool_answer(&answer)
            .then_some(pin)
            .ok_or(Refusal::UNSUPPORTED)
    }

    async fn request(&self, request: Request<Incoming>) -> Result<Response<Body>, Refusal> {
        if request.method() != Method::POST
            || request.uri().path() != "/v1/messages"
            || request.uri().authority().is_some()
        {
            return Err(Refusal::UNKNOWN);
        }
        if policy::check_web(request.headers(), self.port)?
            || !bool::from(policy::caller_key(request.headers())?.ct_eq(self.token.as_bytes()))
        {
            return Err(Refusal::KEY);
        }
        let (body, _permit) = timeout(
            Duration::from_secs(60),
            listener::read_body(request.into_body(), &self.budget),
        )
        .await
        .map_err(|_| Refusal::BODY_TIMEOUT)??;
        let pinned = {
            let mut pin = self.pinned.lock().await;
            if pin.is_none() {
                *pin = Some(self.probe().await?);
            }
            *pin
        };
        let mut reply = self.send(Value::Object(body), pinned).await?;
        for name in [
            "anima-copy",
            "anima-node",
            "anima-node-name",
            "anima-engine",
            "anima-choice",
            "anima-peer-layers",
        ] {
            reply.headers_mut().remove(name);
        }
        Ok(reply)
    }

    async fn connection(self: Arc<Self>, stream: tokio::net::TcpStream) {
        if !peer::same_user(&stream).await {
            return;
        }
        let service = service_fn(move |request| {
            let agent = Arc::clone(&self);
            async move {
                let reply = agent
                    .request(request)
                    .await
                    .unwrap_or_else(|error| listener::refusal(error, true));
                Ok::<_, Infallible>(reply)
            }
        });
        let _closed = http1::Builder::new()
            .timer(TokioTimer::new())
            .header_read_timeout(Duration::from_secs(10))
            .max_buf_size(64 << 10)
            .serve_connection(TokioIo::new(stream), service)
            .await;
    }

    async fn listen(self, listener: TcpListener) {
        let agent = Arc::new(self);
        let mut jobs = JoinSet::new();
        loop {
            tokio::select! {
                Some(_)=jobs.join_next()=>{},
                accepted=listener.accept()=>{
                    let Ok((stream,_))=accepted else{break};
                    if jobs.len()>=8 {continue}
                    let agent=Arc::clone(&agent);
                    jobs.spawn(agent.connection(stream));
                }
            }
        }
    }
}

/// Test Messages tool support without sending project content.
/// # Errors
/// The model is unavailable or did not return the required tool call.
pub async fn check(origin: Origin, model: String) -> Result<(), chat::ChatError> {
    Agent::new(origin, model, 7342, String::new())
        .await?
        .probe()
        .await?;
    Ok(())
}

/// Owns the private loopback socket and all its connections.
pub struct LocalAgent(tokio::task::JoinHandle<()>);
impl LocalAgent {
    /// Bind a fresh loopback socket for one Claude Code process.
    /// # Errors
    /// The registered hub or a private listener is unavailable.
    pub async fn bind(
        origin: Origin,
        model: String,
        token: String,
    ) -> Result<(Self, u16), chat::ChatError> {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .map_err(|_| Refusal::NODE)?;
        let port = listener.local_addr().map_err(|_| Refusal::NODE)?.port();
        let agent = Agent::new(origin, model, port, token).await?;
        Ok((Self(tokio::spawn(agent.listen(listener))), port))
    }
    pub fn close(&self) {
        self.0.abort();
    }
}
impl Drop for LocalAgent {
    fn drop(&mut self) {
        self.close();
    }
}

#[test]
fn local_agent_requires_the_exact_structured_tool_call() {
    let mut reply = json!({"stop_reason":"tool_use","content":[{"id":"a","type":"tool_use","name":"record_number","input":{"value":7}}]});
    assert!(tool_answer(&reply));
    reply["content"][0]["input"]["value"] = json!("7");
    assert!(!tool_answer(&reply));
    assert!(!tool_answer(&json!({"content":"record_number(7)"})));
}

#[tokio::test]
async fn local_agent_rejects_a_foreign_thread_before_inference() {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let origin = Origin::parse("http://127.0.0.1:1").unwrap();
    let agent = Agent {
        hub: Arc::new(Hub::new(origin, None).unwrap()),
        model: "fixture".to_owned(),
        pinned: Mutex::new(None),
        requests: listener::requests::Requests::default(),
        budget: Semaphore::new(1024),
        port,
        token: "first-thread".to_owned(),
    };
    let lease = LocalAgent(tokio::spawn(agent.listen(listener)));
    let client = reqwest::Client::builder()
        .no_proxy()
        .timeout(Duration::from_secs(8))
        .build()
        .unwrap();
    let request = || client.post(format!("http://127.0.0.1:{port}/v1/messages?beta=true"));
    let foreign = request().bearer_auth("other-thread").send().await.unwrap();
    assert_eq!(foreign.status(), hyper::StatusCode::UNAUTHORIZED);
    let web = request()
        .bearer_auth("first-thread")
        .header("origin", "https://example.invalid")
        .send()
        .await
        .unwrap();
    assert_eq!(web.status(), hyper::StatusCode::FORBIDDEN);
    let invalid = request()
        .bearer_auth("first-thread")
        .body("bad")
        .send()
        .await
        .unwrap();
    assert_eq!(invalid.status(), hyper::StatusCode::BAD_REQUEST);
    lease.close();
}
