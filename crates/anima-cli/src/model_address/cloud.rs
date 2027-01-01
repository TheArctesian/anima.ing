//! The cloud models at the model address (MGW-007, MGW-021). The hub holds the key of the
//! provider, sends the request and writes the record of use.

use std::collections::BTreeMap;
use std::time::Duration;

use bytes::Bytes;
use hyper::header::CONTENT_TYPE;
use hyper::{HeaderMap, Response, StatusCode};
use serde_json::Value;
use serde_json::value::{RawValue, to_raw_value};
use tokio::time::timeout;
use zeroize::Zeroizing;

use crate::hub::Hub;

use super::listener::requests::{Requests, cancelled};
use super::policy::{Endpoint, Refusal};
use super::upstream::{self, Body, Shape};
use super::{hub, protocol, route, usage};

/// The hub waits 10 minutes for a provider, and for Bedrock two times.
const FIRST_BYTE: Duration = Duration::from_mins(23);
const IDLE: Duration = Duration::from_mins(11);
const LIST_TIME: Duration = Duration::from_secs(20);
const MOST_LIST: usize = 4 << 20;
/// Less than for a server of the operator: in memory, JSON can take many times its size.
const MOST_JSON: usize = 16 << 20;
const OPTIONS: &str = "stream_options";

/// A request for a cloud model. Each member stays as the program wrote it, because a provider can
/// read the order of the fields in a schema.
pub(super) struct Request {
    name: String,
    members: BTreeMap<String, Box<RawValue>>,
}

impl Request {
    /// `None` when the request is not for a cloud model. Such a model has the name
    /// `<upstream>/<model>`, and the name of a model of the library has no `/`.
    pub fn read(body: &[u8]) -> Option<Self> {
        let members: BTreeMap<String, Box<RawValue>> = serde_json::from_slice(body).ok()?;
        let name: String = serde_json::from_str(members.get("model")?.get()).ok()?;
        let cloud = name.contains('/') && name.len() <= 255;
        cloud.then_some(Self { name, members })
    }

    /// As [`protocol::ask_for_usage`].
    fn ask_for_usage(&mut self) -> Result<bool, Refusal> {
        let mut asked = serde_json::Map::new();
        for name in ["stream", OPTIONS] {
            if let Some(value) = self.members.get(name) {
                let value = serde_json::from_str(value.get());
                asked.insert(name.to_owned(), value.map_err(|_| Refusal::BODY_INVALID)?);
            }
        }
        let hide = protocol::ask_for_usage(&mut asked);
        if let Some(options) = asked.get(OPTIONS) {
            let options = to_raw_value(options).map_err(|_| Refusal::BODY_INVALID)?;
            self.members.insert(OPTIONS.to_owned(), options);
        }
        Ok(hide)
    }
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
    mut request: Request,
) -> Result<Response<Body>, Refusal> {
    // The caller asked for one computer, so the prompt must not go to a provider.
    if route::requested_node(headers)?.is_some() {
        return Err(Refusal::NO_COPY);
    }
    let path = endpoint.runtime_path().ok_or(Refusal::UNSUPPORTED)?;
    let hide_usage = matches!(endpoint, Endpoint::Chat) && request.ask_for_usage()?;
    let ticket = requests.begin(route::requested(headers)?, route::seconds(headers)?)?;
    ticket.sent();
    let encoded = serde_json::to_vec(&request.members).map_err(|_| Refusal::BODY_INVALID)?;
    let encoded = Zeroizing::new(encoded);
    let shape = Shape {
        caller_model: request.name,
        hide_usage,
        idle: IDLE,
        most_json: MOST_JSON,
    };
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

#[cfg(test)]
mod tests {
    use super::Request;

    #[test]
    fn mgw_003_the_fields_of_a_member_stay_as_the_program_wrote_them() {
        let schema = r#"{"z":1,"a":{"y":123456789012345678901234567890,"b":0}}"#;
        let body = format!(r#"{{"model":"zed/Big","stream":true,"text":{schema}}}"#);
        let mut request = Request::read(body.as_bytes()).unwrap();
        assert!(request.ask_for_usage().unwrap());
        let sent = serde_json::to_string(&request.members).unwrap();
        assert!(sent.contains(schema), "{sent}");
        assert!(sent.contains(r#""stream_options":{"include_usage":true}"#));
    }

    #[test]
    fn mgw_007_only_a_name_with_a_slash_is_a_cloud_model() {
        for body in [r#"{"model":"qwen"}"#, r#"{"model":7}"#, "{}", "[]", "a/b"] {
            assert!(Request::read(body.as_bytes()).is_none(), "{body}");
        }
    }
}
