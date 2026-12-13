use hyper::Response;
use hyper::header::HeaderValue;
use serde_json::Value;

use crate::hub::Hub;

use super::policy::{Endpoint, Refusal};
use super::upstream::{self, Body};
use super::{hub, inventory, protocol, usage};

pub(super) struct Source<'a> {
    pub hub: &'a Hub,
    pub port: u16,
    pub directory: &'a std::path::Path,
    pub usage: usage::Sink,
}

pub(super) async fn submit(
    source: Source<'_>,
    endpoint: Endpoint,
    headers: &hyper::HeaderMap,
    mut body: serde_json::Map<String, Value>,
) -> Result<Response<Body>, Refusal> {
    let name = body
        .get("model")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty() && name.len() <= 255)
        .ok_or(Refusal::MODEL_UNKNOWN)?
        .to_owned();
    let named_node = headers
        .get("anima-node")
        .map(|value| value.to_str())
        .transpose()
        .map_err(|_| Refusal::NODE)?;
    let mut tracking = usage::Tracking::new(source.usage, "chat_completions");
    let route = hub::route(source.hub, &name, named_node)
        .await
        .inspect_err(|refusal| {
            tracking.finish(refusal.code, protocol::Usage::default());
        })?;
    tracking.routed(&route);
    let folder = source.directory.to_owned();
    let port = source.port;
    let (server, route) = tokio::task::spawn_blocking(move || {
        Ok::<_, Refusal>((inventory::for_copy(&folder, port, &route)?, route))
    })
    .await
    .map_err(|_| Refusal::NODE)
    .and_then(std::convert::identity)
    .inspect_err(|refusal| tracking.finish(refusal.code, protocol::Usage::default()))?;
    let (device, copy) = (route.node.id, route.copy);
    let hide_usage = protocol::rewrite_request(&mut body, copy, matches!(endpoint, Endpoint::Chat));
    if let Some(model) = &server.model_id {
        body.insert("model".into(), Value::String(model.clone()));
    }
    let mut response = upstream::send(
        server,
        upstream::ModelRequest {
            endpoint,
            headers,
            body: &Value::Object(body),
            caller_model: name,
            hide_usage,
        },
        tracking,
    )
    .await?;
    let headers = response.headers_mut();
    add_header(headers, "anima-node", &device.to_string());
    add_header(headers, "anima-copy", &copy.to_string());
    add_header(headers, "anima-choice", &route.choice);
    if route.node.name.len() <= 63
        && route
            .node
            .name
            .bytes()
            .all(|byte| (b' '..=b'~').contains(&byte))
    {
        add_header(headers, "anima-node-name", &route.node.name);
    }
    Ok(response)
}

fn add_header(headers: &mut hyper::HeaderMap, name: &'static str, value: &str) {
    if let Ok(value) = HeaderValue::from_str(value) {
        headers.insert(name, value);
    }
}
