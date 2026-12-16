//! The runtime of each model server of a machine, from the members `installed` and `servers` of its `model_report`
//! (K11 Section 8; RTC-007). The work route keeps only the members of the model state that it reads, so the route of
//! a report hands its body here after it wrote the report.

use std::collections::BTreeMap;
use std::pin::Pin;

use chrono::{DateTime, Utc};
use daemon_core::model_work::names::{Backend, Runtime, Word};
use serde::Deserialize;
use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::model::{RuntimeRelease, ServerRuntime};
use super::store;
use crate::{ids::DeviceId, work::jobs};

/// The most servers of a machine that the hub keeps (K11 Section 11.1).
const MAX_SERVERS: usize = 16;
/// The most installed runtimes of a machine (K11 Section 8).
const MAX_INSTALLED: usize = 16;

#[derive(Deserialize)]
struct Body {
    state: String,
    result: Option<Outcome>,
}

#[derive(Deserialize)]
struct Outcome {
    model: Option<Reported>,
}

#[derive(Deserialize)]
struct Reported {
    installed: Option<Vec<Installed>>,
    #[serde(default)]
    servers: Vec<Server>,
}

#[derive(Deserialize)]
struct Installed {
    runtime: String,
    version: Option<String>,
    backend: Option<String>,
}

#[derive(Deserialize)]
struct Server {
    #[serde(rename = "server")]
    id: Uuid,
    runtime: String,
    #[serde(default)]
    models: Vec<Model>,
}

#[derive(Deserialize)]
struct Model {
    engine: Option<String>,
}

// The private worker keeps its router's server ID. Both the daemon report
// and the client receipt must name a pinned engine and release (C3-AUTO).
pub(in crate::fleet::compute) fn worker(engine: &str, release: &str) -> Option<&'static str> {
    match (engine, release) {
        ("magnitude", "0.3.29") => Some("magnitude"),
        ("rustingstrata", "1.8.5") => Some("rustingstrata"),
        _ => None,
    }
}

fn worker_version(version: &str) -> Option<&'static str> {
    let (engine, release) = version.split_once('-')?;
    worker(engine, release)
}

pub(super) fn private_worker(release: &RuntimeRelease) -> Option<&'static str> {
    if release.runtime != "llama_server" || release.backend.as_deref() != Some("cuda") {
        return None;
    }
    worker_version(release.version.as_deref()?)
}

fn is_version(text: &str) -> bool {
    worker_version(text).is_none()
        && (1..=64).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b".+_-".contains(&byte))
}

/// The release of `runtime` when the machine has exactly one well-formed installed release of it.
fn only_release(installed: &[Installed], runtime: Runtime) -> (Option<String>, Option<String>) {
    let mut releases = installed
        .iter()
        .take(MAX_INSTALLED)
        .filter(|entry| Runtime::parse(&entry.runtime) == Some(runtime))
        .filter_map(|entry| {
            let version = entry.version.as_deref().filter(|text| is_version(text))?;
            let backend = Backend::parse(entry.backend.as_deref()?)?;
            Some((version.to_owned(), backend.as_str().to_owned()))
        });
    match (releases.next(), releases.next()) {
        (Some((version, backend)), None) => (Some(version), Some(backend)),
        _ => (None, None),
    }
}

/// The servers of a report that ends a `model_report` done, with their runtimes; `None` for each other report.
/// A server of a runtime that the hub does not know is left out.
#[must_use]
pub fn of_report(body: &Value) -> Option<Vec<ServerRuntime>> {
    let body = Body::deserialize(body).ok()?;
    if body.state != "done" {
        return None;
    }
    let reported = body.result?.model?;
    let installed = reported.installed?;
    let servers: BTreeMap<Uuid, RuntimeRelease> = reported
        .servers
        .iter()
        .take(MAX_SERVERS)
        .filter_map(|server| {
            let runtime = Runtime::parse(&server.runtime)?;
            let (version, backend) = match &server.models[..] {
                [
                    Model {
                        engine: Some(engine),
                    },
                ] if runtime == Runtime::LlamaServer && worker_version(engine).is_some() => {
                    (Some(engine.clone()), Some("cuda".to_owned()))
                }
                models if models.iter().all(|m| m.engine.is_none()) => {
                    only_release(&installed, runtime)
                }
                _ => return None,
            };
            let release = RuntimeRelease {
                runtime: runtime.as_str().to_owned(),
                version,
                backend,
            };
            Some((server.id, release))
        })
        .collect();
    Some(
        servers
            .into_iter()
            .map(|(server, release)| ServerRuntime { server, release })
            .collect(),
    )
}

/// Keeps the servers of a done `model_report` of `device` at `now`, in the caller's transaction; each other report
/// changes nothing. The work route calls it after it wrote the report (`jobs::ReportNote`).
///
/// # Errors
/// `Database` when they cannot be written.
pub fn note<'a>(
    conn: &'a mut PgConnection,
    device: DeviceId,
    body: &'a Value,
    now: DateTime<Utc>,
) -> Pin<Box<dyn Future<Output = Result<(), jobs::Error>> + Send + 'a>> {
    Box::pin(async move {
        let Some(servers) = of_report(body) else {
            return Ok(());
        };
        store::set_runtimes(conn, device, &servers, now).await?;
        Ok(())
    })
}
