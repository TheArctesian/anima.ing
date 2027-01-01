pub(super) mod requests;

use std::io;
use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use bytes::BytesMut;
use http_body_util::BodyExt as _;
use hyper::body::Incoming;
use hyper::header::{CONNECTION, CONTENT_TYPE, HeaderValue};
use hyper::server::conn::http1;
use hyper::service::service_fn;
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use serde_json::{Value, json};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{Mutex, Semaphore, SemaphorePermit};
use tokio::time::timeout;

use crate::hub::Hub;
use crate::model_library::held_key::{HeldKey, Verdict, ends_header};

use super::policy::{self, DESKTOP_ORIGIN, Endpoint, Refusal};
use super::route::{Source, submit};
use super::upstream::{Body, full};
use super::{cloud, hub, peer, usage};

const BODY_BYTES: usize = 32 << 20;
const AGGREGATE_BYTES: usize = 256 << 20;
const HEADER_TIMEOUT: Duration = Duration::from_secs(10);
const BODY_TIMEOUT: Duration = Duration::from_secs(60);

pub(super) struct ModelAddress {
    hub: Arc<Hub>,
    usage: Arc<usage::Queue>,
    key: Mutex<HeldKey>,
    port: u16,
    inventory: PathBuf,
    bodies: Semaphore,
    requests: requests::Requests,
}

impl ModelAddress {
    pub async fn new(hub: Hub, port: u16, inventory: PathBuf) -> Result<Self, Refusal> {
        let key = hub::key(&hub).await?;
        let hub = Arc::new(hub);
        let usage = usage::Queue::start(Arc::clone(&hub));
        Ok(Self {
            hub,
            usage,
            key: Mutex::new(HeldKey::first(&key)),
            port,
            inventory,
            bodies: Semaphore::new(AGGREGATE_BYTES),
            requests: requests::Requests::default(),
        })
    }

    async fn authorize(&self, key: &[u8]) -> Result<Verdict, Refusal> {
        let mut held = self.key.lock().await;
        let fetched = hub::key(&self.hub).await?;
        let now = chrono::Utc::now();
        held.update(&fetched, now);
        match held.accept(key, now) {
            Verdict::Wrong => Err(Refusal::KEY),
            verdict => Ok(verdict),
        }
    }

    async fn request(&self, request: Request<Incoming>) -> Response<Body> {
        let is_messages = request.uri().path() == "/v1/messages";
        let origin = match policy::check_web(request.headers(), self.port) {
            Ok(origin) => origin,
            Err(error) => return refusal(error, is_messages),
        };
        let mut response = match self.checked(request, origin).await {
            Ok(response) => response,
            Err(error) => refusal(error, is_messages),
        };
        if origin {
            let headers = response.headers_mut();
            headers.insert(
                "access-control-allow-origin",
                HeaderValue::from_static(DESKTOP_ORIGIN),
            );
            headers.insert("vary", HeaderValue::from_static("Origin"));
        }
        response
    }

    async fn checked(
        &self,
        request: Request<Incoming>,
        origin: bool,
    ) -> Result<Response<Body>, Refusal> {
        if request.method() == Method::OPTIONS && origin {
            return Response::builder()
                .status(StatusCode::NO_CONTENT)
                .header("access-control-allow-methods", "GET, POST, DELETE, OPTIONS")
                .header(
                    "access-control-allow-headers",
                    "Authorization, Content-Type, X-Api-Key, Anima-Node, Anima-Wait, Anima-Request",
                )
                .body(full(""))
                .map_err(|_| Refusal::NODE);
        }
        let verdict = self
            .authorize(policy::caller_key(request.headers())?)
            .await?;
        let endpoint = Endpoint::from_request(request.method(), request.uri())?;
        let mut response = match endpoint {
            Endpoint::Status(id, cancel) => {
                answer(StatusCode::OK, &self.requests.status(id, cancel)?)
            }
            Endpoint::Models => answer(
                StatusCode::OK,
                &json!({ "object": "list", "data": cloud::catalogue(&self.hub).await? }),
            ),
            Endpoint::Model => {
                // A program can write the `/` in the name of a cloud model as `%2F`.
                let path = request.uri().path().replace("%2F", "/").replace("%2f", "/");
                let name = path.strip_prefix("/v1/models/").ok_or(Refusal::UNKNOWN)?;
                let model = (cloud::catalogue(&self.hub).await?.into_iter())
                    .find(|entry| entry["id"] == name)
                    .ok_or(Refusal::MODEL_UNKNOWN)?;
                answer(StatusCode::OK, &model)
            }
            Endpoint::Chat | Endpoint::Messages | Endpoint::Responses => {
                self.generate(endpoint, request).await?
            }
        };
        if let Verdict::Old { ends } = verdict
            && let Ok(value) = HeaderValue::from_str(&ends_header(ends))
        {
            response.headers_mut().insert("anima-key-ends", value);
        }
        Ok(response)
    }

    async fn generate(
        &self,
        endpoint: Endpoint,
        request: Request<Incoming>,
    ) -> Result<Response<Body>, Refusal> {
        let (head, body) = request.into_parts();
        let (body, permit) = timeout(BODY_TIMEOUT, read_bytes(body, &self.bodies))
            .await
            .map_err(|_| Refusal::BODY_TIMEOUT)??;
        if let Some(request) = cloud::Request::read(&body) {
            drop(body);
            let hub = (&*self.hub, &self.requests);
            return cloud::submit(hub, endpoint, &head.headers, request).await;
        }
        if !matches!(endpoint, Endpoint::Chat) {
            return Err(Refusal::UNSUPPORTED);
        }
        let body = members(&body)?;
        let response = submit(
            Source {
                pinned: None,
                hub: &self.hub,
                requests: &self.requests,
                progress: &|_| {},
                port: self.port,
                directory: &self.inventory,
                usage: usage::Sink::Queue(Arc::clone(&self.usage)),
            },
            endpoint,
            &head.headers,
            body,
        )
        .await;
        drop(permit);
        response
    }
}

pub(super) async fn read_body(
    body: Incoming,
    budget: &Semaphore,
) -> Result<(serde_json::Map<String, Value>, SemaphorePermit<'_>), Refusal> {
    let (bytes, permit) = read_bytes(body, budget).await?;
    Ok((members(&bytes)?, permit))
}

fn members(body: &[u8]) -> Result<serde_json::Map<String, Value>, Refusal> {
    serde_json::from_slice(body).map_err(|_| Refusal::BODY_INVALID)
}

async fn read_bytes(
    mut body: Incoming,
    budget: &Semaphore,
) -> Result<(BytesMut, SemaphorePermit<'_>), Refusal> {
    // A stalled upload must not reserve a full 32 MiB before it has sent any
    // bytes. Charge each frame before adding it to the address buffer.
    let mut permit = budget
        .try_acquire_many(0)
        .map_err(|_| Refusal::QUEUE_FULL)?;
    let mut bytes = BytesMut::new();
    while let Some(frame) = body.frame().await {
        let Ok(data) = frame.map_err(|_| Refusal::BODY_INVALID)?.into_data() else {
            continue;
        };
        if data.len() > BODY_BYTES.saturating_sub(bytes.len()) {
            return Err(Refusal::TOO_LARGE);
        }
        let count = u32::try_from(data.len()).map_err(|_| Refusal::TOO_LARGE)?;
        permit.merge(
            budget
                .try_acquire_many(count)
                .map_err(|_| Refusal::QUEUE_FULL)?,
        );
        bytes.extend_from_slice(&data);
    }
    Ok((bytes, permit))
}

fn answer(status: StatusCode, value: &Value) -> Response<Body> {
    let mut response = Response::new(full(value.to_string()));
    *response.status_mut() = status;
    response
        .headers_mut()
        .insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
    response
}

pub(super) fn refusal(error: Refusal, messages: bool) -> Response<Body> {
    let info = json!({ "type": "anima_refusal", "code": error.code, "message": error.message });
    let value = if messages {
        json!({ "type": "error", "error": info })
    } else {
        json!({ "error": info })
    };
    let mut answer = answer(error.status, &value);
    if error.code == Refusal::QUEUE_FULL.code {
        answer
            .headers_mut()
            .insert("retry-after", HeaderValue::from_static("5"));
    }
    answer
        .headers_mut()
        .insert(CONNECTION, HeaderValue::from_static("close"));
    answer
}

pub(super) async fn run(service: ModelAddress) -> io::Result<()> {
    let ipv4 = TcpListener::bind((Ipv4Addr::LOCALHOST, service.port)).await?;
    let ipv6 = match TcpListener::bind((Ipv6Addr::LOCALHOST, service.port)).await {
        Ok(listener) => Some(listener),
        Err(error) if error.kind() == io::ErrorKind::AddrNotAvailable => None,
        Err(error) => return Err(error),
    };
    serve(ipv4, ipv6, service).await
}

async fn serve(
    ipv4: TcpListener,
    ipv6: Option<TcpListener>,
    service: ModelAddress,
) -> io::Result<()> {
    let service = Arc::new(service);
    let connections = Arc::new(Semaphore::new(64));
    loop {
        let stream = tokio::select! {
            result = ipv4.accept() => result?.0,
            result = accept_v6(ipv6.as_ref()) => result?,
            result = tokio::signal::ctrl_c() => return result,
        };
        let Ok(permit) = Arc::clone(&connections).try_acquire_owned() else {
            continue;
        };
        let service = Arc::clone(&service);
        tokio::spawn(async move {
            let _permit = permit;
            if !peer::same_user(&stream).await {
                return;
            }
            let handler = service_fn(move |request| {
                let service = Arc::clone(&service);
                async move { Ok::<_, std::convert::Infallible>(service.request(request).await) }
            });
            let _ = http1::Builder::new()
                .timer(TokioTimer::new())
                .header_read_timeout(HEADER_TIMEOUT)
                .max_buf_size(64 << 10)
                .serve_connection(TokioIo::new(stream), handler)
                .await;
        });
    }
}

async fn accept_v6(listener: Option<&TcpListener>) -> io::Result<TcpStream> {
    match listener {
        Some(listener) => listener.accept().await.map(|pair| pair.0),
        None => std::future::pending().await,
    }
}

#[cfg(test)]
#[path = "listener/tests.rs"]
mod tests;
