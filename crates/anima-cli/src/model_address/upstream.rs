pub(super) mod speech;

use std::convert::Infallible;
use std::time::Duration;

use bytes::Bytes;
use futures_util::StreamExt as _;
use http_body_util::combinators::UnsyncBoxBody;
use http_body_util::{BodyExt as _, Full, Limited, StreamBody};
use hyper::body::{Frame, Incoming};
use hyper::header::{ACCEPT, ACCEPT_ENCODING, AUTHORIZATION, CONTENT_TYPE, HOST, RETRY_AFTER};
use hyper::{HeaderMap, Request, Response};
use hyper_util::rt::TokioIo;
use serde_json::Value;
use tokio::net::TcpStream;
use tokio::time::timeout;

use super::inventory::Server;
use super::peer;
use super::policy::{Endpoint, Refusal};
use super::protocol::{self, EventLines};
use super::usage::Tracking;

type BodyError = Box<dyn std::error::Error + Send + Sync>;
pub(super) type Body = UnsyncBoxBody<Bytes, BodyError>;

const CONNECT_WAIT: Duration = Duration::from_secs(5);
const ANSWER_IDLE: Duration = Duration::from_secs(120);

pub(super) fn full(bytes: impl Into<Bytes>) -> Body {
    Full::new(bytes.into())
        .map_err(|error: Infallible| match error {})
        .boxed_unsync()
}

pub(super) struct ModelRequest<'a> {
    pub endpoint: Endpoint,
    pub headers: &'a HeaderMap,
    pub body: &'a Value,
    pub caller_model: String,
    pub hide_usage: bool,
    pub cancel: tokio::sync::watch::Receiver<bool>,
}

pub(super) async fn send(
    server: Server,
    input: ModelRequest<'_>,
    mut tracking: Tracking,
) -> Result<Response<Body>, Refusal> {
    let reply = send_request(server, &input)
        .await
        .inspect_err(|_| tracking.finish("failed", protocol::Usage::default()))?;
    let shape = (input.caller_model, input.hide_usage, ANSWER_IDLE);
    response(reply, shape, tracking).await
}

async fn send_request(
    mut server: Server,
    input: &ModelRequest<'_>,
) -> Result<Response<Incoming>, Refusal> {
    let path = match (server.engine(), input.endpoint) {
        ("magnitude", Endpoint::Messages) => "/anthropic/v1/messages",
        (_, endpoint) => endpoint.runtime_path().ok_or(Refusal::UNSUPPORTED)?,
    };
    let address = (std::net::Ipv4Addr::LOCALHOST, server.port);
    let stream = match timeout(CONNECT_WAIT, TcpStream::connect(address)).await {
        Ok(Ok(stream)) => stream,
        _ => timeout(CONNECT_WAIT, TcpStream::connect(address))
            .await
            .map_err(|_| Refusal::NODE)?
            .map_err(|_| Refusal::NODE)?,
    };
    if !peer::runtime(&stream, &server.take_tree()).await {
        return Err(Refusal::NODE);
    }
    let (mut sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .map_err(|_| Refusal::NODE)?;
    let cancellation = input.cancel.clone();
    tokio::spawn(async move {
        tokio::select! {
            ()=super::listener::requests::cancelled(cancellation)=>(),
            _=connection=>(),
        }
    });

    let encoded =
        zeroize::Zeroizing::new(serde_json::to_vec(input.body).map_err(|_| Refusal::BODY_INVALID)?);
    let mut auth = zeroize::Zeroizing::new(b"Bearer ".to_vec());
    auth.extend_from_slice(server.key.as_bytes());
    let mut authorization = hyper::header::HeaderValue::from_maybe_shared(Bytes::from_owner(auth))
        .map_err(|_| Refusal::NODE)?;
    authorization.set_sensitive(true);
    let mut request = Request::post(path)
        .header(HOST, format!("127.0.0.1:{}", server.port))
        .header(AUTHORIZATION, authorization)
        .header(CONTENT_TYPE, "application/json")
        .header(ACCEPT_ENCODING, "identity");
    for name in [ACCEPT.as_str(), "anthropic-version", "anthropic-beta"] {
        if let Some(value) = input.headers.get(name) {
            request = request.header(name, value);
        }
    }
    let request = request
        .body(Full::new(Bytes::from_owner(encoded)))
        .map_err(|_| Refusal::NODE)?;
    timeout(ANSWER_IDLE, sender.send_request(request))
        .await
        .map_err(|_| Refusal::NODE)?
        .map_err(|_| Refusal::NODE)
}

/// The answer with the name that the caller used. `idle` is the longest silence.
pub(super) async fn response<B>(
    reply: Response<B>,
    (caller_model, hide_usage, idle): (String, bool, Duration),
    mut tracking: Tracking,
) -> Result<Response<Body>, Refusal>
where
    B: hyper::body::Body<Data = Bytes> + Send + Unpin + 'static,
    B::Error: Into<BodyError>,
{
    let (head, body) = reply.into_parts();
    let content_type = head
        .headers
        .get(CONTENT_TYPE)
        .cloned()
        .ok_or(Refusal::NODE)?;
    let content = content_type.to_str().map_err(|_| Refusal::NODE)?;
    let media_type = content.split(';').next().unwrap_or_default().trim();
    let body = if media_type == "text/event-stream" && head.status.is_success() {
        let lines = EventLines::new(caller_model, hide_usage);
        stream_reply(body, lines, idle, tracking)
    } else if media_type == "application/json" {
        let (rewritten, usage) = json_reply(body, &caller_model, idle)
            .await
            .inspect_err(|_| tracking.finish("failed", protocol::Usage::default()))?;
        tracking.first_byte();
        tracking.finish(
            if head.status.is_success() {
                "done"
            } else {
                "failed"
            },
            usage,
        );
        full(rewritten)
    } else {
        tracking.finish("failed", protocol::Usage::default());
        return Err(Refusal::NODE);
    };
    let mut response = Response::builder()
        .status(head.status)
        .header(CONTENT_TYPE, content_type);
    if let Some(seconds) = head.headers.get(RETRY_AFTER) {
        response = response.header(RETRY_AFTER, seconds);
    }
    response.body(body).map_err(|_| Refusal::NODE)
}

async fn json_reply<B>(
    body: B,
    caller_model: &str,
    idle: Duration,
) -> Result<(Bytes, protocol::Usage), Refusal>
where
    B: hyper::body::Body<Data = Bytes>,
    B::Error: Into<BodyError>,
{
    let collected = timeout(idle, Limited::new(body, protocol::MAX_JSON_REPLY).collect())
        .await
        .map_err(|_| Refusal::NODE)?
        .map_err(|_| Refusal::NODE)?
        .to_bytes();
    protocol::json_reply(&collected, caller_model).map_err(|_| Refusal::NODE)
}

fn stream_reply<B>(body: B, lines: EventLines, idle: Duration, tracking: Tracking) -> Body
where
    B: hyper::body::Body<Data = Bytes> + Send + Unpin + 'static,
    B::Error: Into<BodyError>,
{
    let state = (body.into_data_stream(), Bytes::new(), lines, tracking);
    let items = futures_util::stream::try_unfold(
        state,
        move |(mut stream, mut chunk, mut lines, mut tracking)| async move {
            loop {
                while !chunk.is_empty() {
                    if let Some(line) = lines
                        .next(&mut chunk)
                        .inspect_err(|_| tracking.finish("failed", lines.usage()))?
                    {
                        tracking.emitted(&line, lines.usage());
                        return Ok::<_, BodyError>(Some((
                            Frame::data(line),
                            (stream, chunk, lines, tracking),
                        )));
                    }
                }
                let Some(next) = timeout(idle, stream.next())
                    .await
                    .inspect_err(|_| tracking.finish("failed", lines.usage()))?
                else {
                    tracking.finish("failed", lines.usage());
                    lines.finish()?;
                    return Ok(None);
                };
                chunk = next
                    .inspect_err(|_| tracking.finish("failed", lines.usage()))
                    .map_err(Into::into)?;
            }
        },
    );
    StreamBody::new(items).boxed_unsync()
}
