use super::listener::requests::{Requests, Ticket, cancelled};
use hyper::Response;
use hyper::header::HeaderValue;
use serde_json::Value;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

use crate::hub::Hub;

use super::policy::{Endpoint, Refusal};
use super::upstream::{self, Body};
use super::{hub, inventory, protocol, usage};

pub(super) struct Source<'a> {
    pub hub: &'a Arc<Hub>,
    pub requests: &'a Requests,
    pub progress: &'a (dyn Fn(&'static str) + Sync),
    pub port: u16,
    pub directory: &'a std::path::Path,
    pub usage: usage::Sink,
}

fn requested_model(body: &serde_json::Map<String, Value>) -> Result<String, Refusal> {
    body.get("model")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty() && name.len() <= 255)
        .map(str::to_owned)
        .ok_or(Refusal::MODEL_UNKNOWN)
}

fn requested_node(headers: &hyper::HeaderMap) -> Result<Option<&str>, Refusal> {
    headers
        .get("anima-node")
        .map(|value| value.to_str())
        .transpose()
        .map_err(|_| Refusal::NODE)
}

pub(super) async fn submit(
    source: Source<'_>,
    endpoint: Endpoint,
    headers: &hyper::HeaderMap,
    mut body: serde_json::Map<String, Value>,
) -> Result<Response<Body>, Refusal> {
    let name = requested_model(&body)?;
    let named_node = requested_node(headers)?;
    let wait = seconds(headers)?;
    let ticket = source.requests.begin(requested(headers)?, wait)?;
    let mut tracking = usage::Tracking::new(source.usage, "chat_completions");
    let readiness = ready(
        (source.hub, source.directory, source.port),
        (&name, named_node),
        (wait, &ticket, source.progress),
        &mut tracking,
    );
    let result = tokio::select! {
        biased;
        ()=cancelled(ticket.signal())=>return Err(Refusal::CANCELLED),
        result=readiness=>result,
    };
    let (server, route) = result.inspect_err(|refusal| {
        ticket.fail(*refusal);
        tracking.finish(refusal.code, protocol::Usage::default());
    })?;
    ticket.ready(&route.node.name, route.copy);
    tracking.routed(&route);
    tracking.placement(&server);
    let engine = (
        server.engine(),
        server.dispatch.as_ref().map(|stamp| stamp.peer_layers),
    );
    (source.progress)(engine.0);
    let copy = route.copy;
    let hide_usage = protocol::rewrite_request(&mut body, copy, matches!(endpoint, Endpoint::Chat));
    if let Some(model) = &server.model_id {
        body.insert("model".into(), Value::String(model.clone()));
    }
    let body = Value::Object(body);
    let sending = upstream::send(
        server,
        upstream::ModelRequest {
            endpoint,
            headers,
            body: &body,
            caller_model: name,
            hide_usage,
            cancel: ticket.signal(),
        },
        tracking,
    );
    let mut response = tokio::select! {
        biased;
        ()=cancelled(ticket.signal())=>return Err(Refusal::CANCELLED),
        result=sending=>result.inspect_err(|error|ticket.fail(*error))?,
    };
    if !response.status().is_success() {
        ticket.fail(Refusal::NODE);
    }
    response = response.map(|body| ticket.observe(body));
    stamp(&mut response, &route, engine);
    Ok(response)
}

fn stamp(response: &mut Response<Body>, route: &hub::Route, (engine, layers): (&str, Option<u16>)) {
    let (device, copy) = (route.node.id, route.copy);
    let headers = response.headers_mut();
    add_header(headers, "anima-node", &device.to_string());
    add_header(headers, "anima-copy", &copy.to_string());
    add_header(headers, "anima-engine", engine);
    if let Some(n) = layers {
        add_header(headers, "anima-peer-layers", &n.to_string());
    }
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
}

fn add_header(headers: &mut hyper::HeaderMap, name: &'static str, value: &str) {
    if let Ok(value) = HeaderValue::from_str(value) {
        headers.insert(name, value);
    }
}

fn requested(headers: &hyper::HeaderMap) -> Result<Option<Uuid>, Refusal> {
    let mut values = headers.get_all("anima-request").iter();
    let Some(value) = values.next() else {
        return Ok(None);
    };
    if values.next().is_some() {
        return Err(Refusal::REQUEST);
    }
    value
        .to_str()
        .ok()
        .and_then(|s| s.parse().ok())
        .map(Some)
        .ok_or(Refusal::REQUEST)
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

// A route poll may already have queued a job when the socket closes.
// Keep its identity until the reply arrives even if the caller has gone.
struct Claim {
    id: Uuid,
    hub: Arc<Hub>,
    pending: Mutex<Option<(Uuid, Uuid)>>,
}

impl Claim {
    fn start(hub: &Arc<Hub>) -> Arc<Self> {
        Arc::new(Self {
            id: Uuid::new_v4(),
            hub: Arc::clone(hub),
            pending: Mutex::new(None),
        })
    }

    async fn poll(
        self: Arc<Self>,
        model: String,
        node: Option<String>,
        poll: (u16, bool),
    ) -> Result<hub::Poll, Refusal> {
        let reply = hub::route(
            &self.hub,
            &model,
            node.as_deref(),
            (poll.0, poll.1, self.id),
        )
        .await?;
        let (copy, pending) = match &reply {
            hub::Poll::Loading(load) => (load.copy, load.copy.zip(load.load_job)),
            hub::Poll::Ready(route) => (Some(route.copy), None),
        };
        let mut previous = self.pending.lock().map_err(|_| Refusal::NODE)?;
        // A completed or superseded job for this copy no longer needs a
        // cancellation. Only release the old claim when rerouted elsewhere.
        if let Some(old) = *previous
            && Some(old.0) != copy
        {
            self.stop(old);
        }
        *previous = pending;
        Ok(reply)
    }
    fn stop(&self, (copy, job): (Uuid, Uuid)) {
        let hub = Arc::clone(&self.hub);
        let waiter = self.id;
        tokio::spawn(async move {
            if hub::stop(&hub, copy, job, waiter).await.is_err() {
                eprintln!("The model load cancellation could not reach the hub.");
            }
        });
    }
}

impl Drop for Claim {
    fn drop(&mut self) {
        if let Ok(pending) = self.pending.get_mut()
            && let Some(ids) = pending.take()
        {
            self.stop(ids);
        }
    }
}

async fn ready(
    (hub, directory, port): (&Arc<Hub>, &std::path::Path, u16),
    (model, node): (&str, Option<&str>),
    (wait, ticket, progress): (u16, &Ticket, &(dyn Fn(&'static str) + Sync)),
    tracking: &mut usage::Tracking,
) -> Result<(inventory::Server, hub::Route), Refusal> {
    use tokio::time::{Duration, Instant, sleep, timeout_at};
    let claim = Claim::start(hub);
    let deadline = Instant::now() + Duration::from_secs(wait.into());
    let mut refresh = false;
    let mut waiting = false;
    loop {
        let poll = tokio::spawn(Arc::clone(&claim).poll(
            model.to_owned(),
            node.map(str::to_owned),
            (wait, refresh),
        ));
        let route = async { poll.await.map_err(|_| Refusal::HUB)? };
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
            Ok(hub::Poll::Loading(load)) => {
                progress(match load.step.as_deref() {
                    Some("report") => "report",
                    Some("validate") => "validate",
                    _ => "load",
                });
                ticket.loading(load.node.map(|n| n.name), load.copy);
                Err(Refusal::BUSY)
            }
            Ok(hub::Poll::Ready(route)) => {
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
    fn one_request_uuid_only() {
        let mut headers = hyper::HeaderMap::new();
        assert!(requested(&headers).unwrap().is_none());
        let id = Uuid::new_v4();
        headers.insert("anima-request", id.to_string().parse().unwrap());
        assert_eq!(requested(&headers).unwrap(), Some(id));
        headers.append("anima-request", id.to_string().parse().unwrap());
        assert!(requested(&headers).is_err());
        headers.insert("anima-request", HeaderValue::from_static("wrong"));
        assert!(requested(&headers).is_err());
    }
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
