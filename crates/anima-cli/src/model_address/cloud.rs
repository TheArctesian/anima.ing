//! The cloud models at the model address (MGW-007, MGW-021). The hub holds the key of the
//! provider, sends the request and writes the record of use.

use std::time::Duration;

use bytes::Bytes;
use hyper::header::CONTENT_TYPE;
use hyper::{HeaderMap, Response, StatusCode};
use serde_json::Value;
use tokio::time::timeout;
use zeroize::Zeroizing;

use crate::hub::Hub;

use super::listener::requests::{Requests, cancelled};
use super::policy::{Endpoint, Refusal};
use super::upstream::{self, Body};
use super::{hub, protocol, route, usage};

/// The hub waits 10 minutes for a provider, and for Bedrock two times.
const FIRST_BYTE: Duration = Duration::from_mins(23);
const IDLE: Duration = Duration::from_mins(11);
const LIST_TIME: Duration = Duration::from_secs(20);
const MOST_LIST: usize = 4 << 20;

/// A cloud model has the name `<upstream>/<model>`. The name of a model of the library has no `/`.
pub(super) fn is_cloud(body: &serde_json::Map<String, Value>) -> bool {
    (body.get("model").and_then(Value::as_str)).is_some_and(|name| name.contains('/'))
}

/// The models of the library and the cloud models that the operator offers.
pub(super) async fn catalogue(hub: &Hub) -> Result<Vec<Value>, Refusal> {
    let mut models = hub::models(hub).await?;
    models.extend(
        timeout(LIST_TIME, offered(hub))
            .await
            .map_err(|_| Refusal::HUB)??,
    );
    models.sort_by(|one, two| one["id"].as_str().cmp(&two["id"].as_str()));
    Ok(models)
}

async fn offered(hub: &Hub) -> Result<Vec<Value>, Refusal> {
    let listed = hub.gateway("/v1/models", HeaderMap::new(), None).await;
    let mut listed = listed.map_err(|_| Refusal::HUB)?;
    // A hub of before the gateway answers with its web page or with 404.
    if !is_model_answer(listed.headers()) {
        return Ok(Vec::new());
    }
    if !listed.status().is_success() {
        return Err(Refusal::HUB);
    }
    let mut text = Vec::new();
    while let Some(part) = listed.chunk().await.map_err(|_| Refusal::HUB)? {
        if part.len() > MOST_LIST - text.len() {
            return Err(Refusal::HUB);
        }
        text.extend_from_slice(&part);
    }
    let mut list: Value = serde_json::from_slice(&text).map_err(|_| Refusal::HUB)?;
    match list["data"].take() {
        Value::Array(models) => Ok(models),
        _ => Err(Refusal::HUB),
    }
}

fn is_model_answer(headers: &HeaderMap) -> bool {
    let media = headers.get(CONTENT_TYPE).and_then(|v| v.to_str().ok());
    let media = media.and_then(|text| text.split(';').next());
    matches!(
        media.map(str::trim),
        Some("application/json" | "text/event-stream")
    )
}

pub(super) async fn submit(
    (hub, requests): (&Hub, &Requests),
    endpoint: Endpoint,
    headers: &HeaderMap,
    mut body: serde_json::Map<String, Value>,
) -> Result<Response<Body>, Refusal> {
    let name = route::requested_model(&body)?;
    // The caller asked for one computer, so the prompt must not go to a provider.
    if route::requested_node(headers)?.is_some() {
        return Err(Refusal::NO_COPY);
    }
    let path = endpoint.runtime_path().ok_or(Refusal::UNSUPPORTED)?;
    let hide_usage = matches!(endpoint, Endpoint::Chat) && protocol::ask_for_usage(&mut body);
    let ticket = requests.begin(route::requested(headers)?, route::seconds(headers)?)?;
    ticket.sent();
    let encoded = Zeroizing::new(serde_json::to_vec(&body).map_err(|_| Refusal::BODY_INVALID)?);
    drop(body);
    let sending = async {
        let sent = hub.gateway(path, passed(headers), Some(Bytes::from_owner(encoded)));
        let reply = timeout(FIRST_BYTE, sent)
            .await
            .map_err(|_| Refusal::HUB)?
            .map_err(|_| Refusal::HUB)?;
        if !is_model_answer(reply.headers()) {
            return Err(match reply.status() {
                StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED => Refusal::HUB_OLD,
                _ => Refusal::HUB,
            });
        }
        // The hub writes the record, so this address reports none (MGW-012).
        let tracking = usage::Tracking::new(usage::Sink::Hub, path);
        let shape = (name, hide_usage, IDLE);
        upstream::response(reply.into(), shape, tracking).await
    };
    let response = tokio::select! {
        biased;
        () = cancelled(ticket.signal()) => return Err(Refusal::CANCELLED),
        result = sending => result.inspect_err(|error| ticket.fail(*error))?,
    };
    if !response.status().is_success() {
        ticket.fail(Refusal::HUB);
    }
    Ok(response.map(|body| ticket.observe(body)))
}

/// Only these headers of a program go on (MGW-003).
fn passed(headers: &HeaderMap) -> HeaderMap {
    let mut passed = HeaderMap::new();
    for name in ["anthropic-version", "anthropic-beta"] {
        if let Some(value) = headers.get(name) {
            passed.insert(name, value.clone());
        }
    }
    passed
}
