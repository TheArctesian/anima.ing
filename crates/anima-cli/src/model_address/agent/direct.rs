//! Native runtime inventory. Never follow redirects or pass caller headers.
use super::super::{peer, policy::Refusal, upstream::Body};
use http_body_util::BodyExt as _;
use hyper::Response;
use serde_json::{Value, json};
use std::time::Duration;
use tokio::time::timeout;
use uuid::Uuid;

mod context;
mod custom;
pub mod endpoints;
pub mod manage;
mod studio;
mod transport;
use transport::{connected, query, request};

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
        return custom::resolve(rest, &endpoints::ports());
    }
    builtin_target(id)
}

/// Managed workspaces only support the built-in runtimes.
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

pub async fn inventory() -> Vec<Value> {
    let (mut rows, custom) = tokio::join!(builtin_inventory(), custom::inventory());
    rows.extend(custom);
    rows
}

pub async fn builtin_inventory() -> Vec<Value> {
    let wait = Duration::from_secs(5);
    let (a, b) = tokio::join!(timeout(wait, ollama()), timeout(wait, studio::inventory()));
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
            studio::inventory()
                .await?
                .into_iter()
                .find(|m| m["id"] == id)?,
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
    assert_eq!(studio::legacy(&studio).unwrap()["loaded"], false);
    studio["type"] = json!("embeddings");
    assert!(studio::legacy(&studio).is_none());
    assert!(target("@ollama/").is_none());
}
