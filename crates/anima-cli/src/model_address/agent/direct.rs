//! Native runtime inventory. Never follow redirects or pass caller headers.
use super::super::{peer, policy::Refusal, upstream::Body};
use http_body_util::{BodyExt as _, Full, Limited};
use hyper::{Request, Response, body::Bytes};
use hyper_util::rt::TokioIo;
use serde_json::{Value, json};
use std::{net::Ipv4Addr, time::Duration};
use tokio::{net::TcpStream, time::timeout};
use uuid::Uuid;

mod context;
mod custom;
pub mod manage;

const OLLAMA: u16 = 11434;
const STUDIO: u16 = 1234;

/// Keep unavailable or malformed runtime IDs off the registered route.
#[must_use]
pub fn reserved(id: &str) -> bool {
    matches!(
        id.trim().split('/').next(),
        Some("@ollama" | "@lmstudio" | "@local")
    )
}

#[must_use]
pub fn target(id: &str) -> Option<(u16, &str)> {
    if let Some(rest) = id.strip_prefix("@local/") {
        return custom::resolve(rest, &custom::ports());
    }
    builtin_target(id)
}

/// Managed workspaces and remote launches only support the built-in runtimes.
#[must_use]
pub fn builtin_target(id: &str) -> Option<(u16, &str)> {
    let (runtime, name) = id.split_once('/')?;
    if name.trim().is_empty() || id.len() > 255 || id.chars().any(char::is_control) {
        return None;
    }
    Some((
        match runtime {
            "@ollama" => OLLAMA,
            "@lmstudio" => STUDIO,
            _ => return None,
        },
        name,
    ))
}

async fn request(
    port: u16,
    path: &str,
    data: Option<Value>,
) -> Result<Response<hyper::body::Incoming>, Refusal> {
    let (reply, mut guard) = connected(port, path, data).await?;
    guard.0 = None;
    Ok(reply)
}

// Management holds this guard through the last progress frame. Even when
// Ollama stalls, cancelling the request closes the underlying socket.
struct Connection(Option<tokio::task::AbortHandle>);

impl Drop for Connection {
    fn drop(&mut self) {
        if let Some(handle) = &self.0 {
            handle.abort();
        }
    }
}

async fn connected(
    port: u16,
    path: &str,
    data: Option<Value>,
) -> Result<(Response<hyper::body::Incoming>, Connection), Refusal> {
    let stream = TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .map_err(|_| Refusal::NODE)?;
    if !peer::runtime_owner(&stream, port == OLLAMA).await {
        return Err(Refusal::NODE);
    }
    let (mut client, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .map_err(|_| Refusal::NODE)?;
    let guard = Connection(Some(tokio::spawn(connection).abort_handle()));
    let req = Request::builder()
        .uri(path)
        .method(if data.is_some() { "POST" } else { "GET" })
        .header("host", format!("127.0.0.1:{port}"))
        .header("content-type", "application/json")
        .body(Full::new(Bytes::from(
            data.map_or_else(String::new, |v| v.to_string()),
        )))
        .map_err(|_| Refusal::BODY_INVALID)?;
    let reply = client.send_request(req).await.map_err(|_| Refusal::NODE)?;
    if !reply.status().is_success() {
        return Err(Refusal::UNSUPPORTED);
    }
    Ok((reply, guard))
}

async fn query(port: u16, path: &str, data: Option<Value>) -> Option<Value> {
    let body = request(port, path, data).await.ok()?.into_body();
    let bytes = Limited::new(body, 4 << 20).collect().await.ok()?.to_bytes();
    serde_json::from_slice(&bytes).ok()
}

fn local_metadata(model: &Value) -> bool {
    model.is_object()
        && model["remote_model"].is_null()
        && model["remote_host"].is_null()
        && model["remote"] != true
        && model["cloud"] != true
}

fn installed(model: &Value) -> bool {
    local_metadata(model)
        && model["model"].as_str().is_some_and(|s| {
            let name = s.to_ascii_lowercase();
            !name.contains(":cloud") && !name.ends_with("-cloud") && !name.contains("-cloud:")
        })
        && model["digest"].as_str().is_some_and(|s| !s.is_empty())
        && model["size"].as_u64().is_some_and(|s| s > 0)
}

async fn ollama_row(entry: &Value, current: &Value) -> Option<Value> {
    let name = entry["model"].as_str()?;
    let loaded = current["models"].as_array().and_then(|list| {
        list.iter()
            .find(|m| m["model"] == name && m["digest"] == entry["digest"])
    });
    let info = query(OLLAMA, "/api/show", Some(json!({"model":name}))).await?;
    if !local_metadata(&info) {
        return None;
    }
    let maximum = context::ollama_max(&info);
    let active = loaded.and_then(|v| context::tokens(&v["context_length"]));
    Some(json!({
        "id":format!("@ollama/{name}"), "runtime":"Ollama", "loaded":loaded.is_some(),
        "bytes":entry["size"], "vram":loaded.map(|v|&v["size_vram"]),
        "residentBytes":loaded.map(|v|&v["size"]),
        "context":context::effective(active, maximum), "maxContext":maximum, "capabilities":info["capabilities"]
    }))
}

async fn ollama() -> Option<Vec<Value>> {
    use futures_util::StreamExt as _;
    use tokio::time::{Instant, timeout_at};
    // Keep completed rows when a slow model exhausts the discovery budget.
    let deadline = Instant::now() + Duration::from_millis(4700);
    let (tags, current) = tokio::join!(
        query(OLLAMA, "/api/tags", None),
        timeout(Duration::from_secs(1), query(OLLAMA, "/api/ps", None))
    );
    let tags = tags?;
    let current = current.ok().flatten().unwrap_or_default();
    let mut entries = tags["models"]
        .as_array()?
        .iter()
        .filter(|v| installed(v))
        .take(128);
    let mut jobs = futures_util::stream::FuturesUnordered::new();
    for entry in entries.by_ref().take(4) {
        jobs.push(ollama_row(entry, &current));
    }
    let mut rows = vec![];
    while let Ok(Some(row)) = timeout_at(deadline, jobs.next()).await {
        rows.extend(row);
        if let Some(entry) = entries.next() {
            jobs.push(ollama_row(entry, &current));
        }
    }
    rows.sort_unstable_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
    Some(rows)
}

fn studio_row(m: &Value) -> Option<Value> {
    let id = m["id"].as_str()?;
    if !local_metadata(m)
        || !matches!(m["type"].as_str(), Some("llm" | "vlm"))
        || !matches!(
            m["state"].as_str(),
            Some("loaded" | "not-loaded" | "unloaded")
        )
    {
        return None;
    }
    let maximum = context::tokens(&m["max_context_length"]);
    let active = (m["state"] == "loaded")
        .then(|| context::tokens(&m["loaded_context_length"]))
        .flatten();
    Some(json!({
        "id":format!("@lmstudio/{id}"),"runtime":"LM Studio",
        "bytes":m["size_bytes"], "maxContext":maximum,
        "context":context::effective(active, maximum),"loaded":m["state"]=="loaded",
        "capabilities":m["capabilities"]
    }))
}

async fn studio() -> Option<Vec<Value>> {
    let list = query(STUDIO, "/api/v0/models", None).await?;
    Some(
        list["data"]
            .as_array()?
            .iter()
            .filter_map(studio_row)
            .take(128)
            .collect(),
    )
}

pub async fn inventory() -> Vec<Value> {
    let (mut rows, custom) = tokio::join!(builtin_inventory(), custom::inventory());
    rows.extend(custom);
    rows
}

pub async fn builtin_inventory() -> Vec<Value> {
    let wait = Duration::from_secs(5);
    let (a, b) = tokio::join!(timeout(wait, ollama()), timeout(wait, studio()));
    [a, b]
        .into_iter()
        .filter_map(|v| v.ok().flatten())
        .flatten()
        .filter(|m| m["id"].as_str().is_some_and(|id| target(id).is_some()))
        .collect()
}

pub(in crate::model_address) async fn infer(
    id: &str,
    path: &str,
    mut body: Value,
    pinned: Option<(Uuid, Uuid)>,
) -> Result<Response<Body>, Refusal> {
    let (port, name) = target(id).ok_or(Refusal::UNSUPPORTED)?;
    let (identity, window) = timeout(Duration::from_secs(8), identity(port, name, id))
        .await
        .ok()
        .flatten()
        .ok_or(Refusal::NODE)?;
    if pinned.is_some_and(|expected| expected != identity) {
        return Err(Refusal::NODE);
    }
    context::budget(path, &mut body, window);
    body["model"] = json!(name);
    let reply = timeout(Duration::from_mins(15), request(port, path, Some(body)))
        .await
        .map_err(|_| Refusal::NODE)??;
    let mut response = Response::builder().extension(identity);
    if let Some(content) = reply.headers().get("content-type") {
        response = response.header("content-type", content);
    }
    response
        .body(
            reply
                .into_body()
                .map_err(|e| -> Box<dyn std::error::Error + Send + Sync> { Box::new(e) })
                .boxed_unsync(),
        )
        .map_err(|_| Refusal::NODE)
}

/// Resolve only the selected model before configuring a local agent process.
pub async fn context_window(id: &str) -> Option<u32> {
    let (port, name) = target(id)?;
    timeout(Duration::from_secs(2), identity(port, name, id))
        .await
        .ok()??
        .1
}

// Recheck the installed model before every turn. Ollama tags can be reassigned.
async fn identity(port: u16, name: &str, id: &str) -> Option<((Uuid, Uuid), Option<u32>)> {
    use sha2::{Digest as _, Sha256};
    let (identity, row) = if port == OLLAMA {
        let (tags, current) = tokio::join!(
            query(port, "/api/tags", None),
            timeout(Duration::from_secs(1), query(port, "/api/ps", None))
        );
        let tags = tags?;
        let model = tags["models"]
            .as_array()?
            .iter()
            .find(|m| m["model"] == name && installed(m))?;
        let current = current.ok().flatten().unwrap_or_default();
        (
            model["digest"].as_str()?.to_owned(),
            ollama_row(model, &current).await?,
        )
    } else if port == STUDIO {
        (
            id.to_owned(),
            studio().await?.into_iter().find(|m| m["id"] == id)?,
        )
    } else {
        let row = custom::models(port)
            .await
            .into_iter()
            .find(|m| m["id"] == id)?;
        (id.to_owned(), row)
    };
    let hash = Sha256::digest(identity.as_bytes());
    Some((
        (
            Uuid::from_slice(&hash[..16]).ok()?,
            Uuid::from_slice(&hash[16..]).ok()?,
        ),
        context::tokens(&row["context"]),
    ))
}

#[test]
fn local_agent_discovery_skips_cloud_and_non_chat_entries() {
    let mut entry = json!({"model":"foo:7b","digest":"hash","size":12});
    assert!(installed(&entry));
    entry["remote_host"] = json!("https://example.invalid");
    assert!(!installed(&entry));
    assert!(!installed(
        &json!({"model":"foo:7b-cloud","digest":"hash","size":12})
    ));
    let mut studio = json!({"id":"foo","type":"llm","state":"not-loaded"});
    assert_eq!(studio_row(&studio).unwrap()["loaded"], false);
    studio["type"] = json!("embeddings");
    assert!(studio_row(&studio).is_none());
    assert!(target("@ollama/").is_none());
}
