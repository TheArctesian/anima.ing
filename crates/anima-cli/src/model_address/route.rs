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
    let wait = seconds(headers)?;
    let (server, route) = ready(
        (source.hub, source.directory, source.port),
        (&name, named_node),
        wait,
        &mut tracking,
    )
    .await
    .inspect_err(|refusal| {
        tracking.finish(refusal.code, protocol::Usage::default());
    })?;
    tracking.routed(&route);
    let engine = server.engine();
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
    add_header(headers, "anima-engine", engine);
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

fn seconds(headers: &hyper::HeaderMap) -> Result<u16, Refusal> {
    let mut values = headers.get_all("anima-wait").iter();
    let Some(value) = values.next() else {
        return Ok(120);
    };
    let text = value.to_str().map_err(|_| Refusal::WAIT)?;
    if values.next().is_some() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Refusal::WAIT);
    }
    text.parse().ok().filter(|n| *n <= 900).ok_or(Refusal::WAIT)
}

async fn ready(
    (hub, directory, port): (&Hub, &std::path::Path, u16),
    (model, node): (&str, Option<&str>),
    wait: u16,
    tracking: &mut usage::Tracking,
) -> Result<(inventory::Server, hub::Route), Refusal> {
    use tokio::time::{Duration, Instant, sleep, timeout_at};
    let deadline = Instant::now() + Duration::from_secs(wait.into());
    let mut waiting = false;
    let mut refresh = false;
    loop {
        let route = hub::route(hub, model, node, (wait, refresh));
        let result = if wait == 0 {
            route.await
        } else {
            timeout_at(deadline, route)
                .await
                .unwrap_or(Err(Refusal::TIMEOUT))
        };
        refresh = false;
        let result = match result {
            Err(e) => Err(e),
            Ok(route) => {
                let folder = directory.to_owned();
                let pair = tokio::task::spawn_blocking(move || {
                    inventory::for_copy(&folder, port, &route).map(|server| (server, route))
                })
                .await
                .map_err(|_| Refusal::NODE)?;
                refresh = matches!(pair,Err(e) if e.code==Refusal::BUSY.code);
                pair
            }
        };
        if waiting {
            tracking.waited();
        }
        if wait == 0 || !matches!(result,Err(e) if e.code==Refusal::BUSY.code) {
            return result;
        }
        waiting = true;
        if timeout_at(deadline, sleep(Duration::from_secs(2)))
            .await
            .is_err()
            || Instant::now() >= deadline
        {
            tracking.waited();
            return Err(Refusal::TIMEOUT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_wait() {
        let mut h = hyper::HeaderMap::new();
        assert_eq!(seconds(&h).ok(), Some(120));
        assert_eq!(
            seconds(&super::super::chat::local_headers()).ok(),
            Some(900)
        );
        for bad in ["-1", "+2", "1.5", "", "901", "999999999"] {
            h.insert("anima-wait", HeaderValue::from_static(bad));
            assert!(seconds(&h).is_err());
        }
        h.insert("anima-wait", HeaderValue::from_static("0"));
        assert_eq!(seconds(&h).ok(), Some(0));
        h.append("anima-wait", HeaderValue::from_static("900"));
        assert!(seconds(&h).is_err());
    }
}
