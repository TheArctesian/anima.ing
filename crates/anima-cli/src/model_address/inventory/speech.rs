//! The speech model of this computer in `voice.json` (contracts/compute/voice-models.md, Section 5).

use std::path::Path;

use base64::Engine as _;
use serde::Deserialize;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{RuntimeTree, Tree, private_bytes, read_secret, runtime_tree};

const FILE: &str = "voice.json";
const VERSION: u8 = 1;
const RUNTIME: &str = "anima_speech";

/// Why this computer cannot hear now.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum NotReady {
    #[error("voice models are off on this computer")]
    Off,
    #[error("the speech model is loading")]
    Loading,
    /// The word of the daemon for the reason, for example `memory_busy`.
    #[error("the speech model is stopped")]
    Stopped(String),
    /// The file is not there, or it is not the private file of this user.
    #[error("the daemon does not say where the speech model is")]
    NoAnswer,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Published {
    version: u8,
    #[serde(rename = "device")]
    _device: Uuid,
    #[serde(rename = "written")]
    _written: chrono::DateTime<chrono::Utc>,
    speech: Job,
    #[serde(rename = "choice")]
    _choice: serde::de::IgnoredAny,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Job {
    state: String,
    reason: Option<String>,
    server: Option<Server>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Server {
    #[serde(rename = "copy")]
    _copy: Uuid,
    runtime: String,
    port: u16,
    #[serde(deserialize_with = "read_secret")]
    key: Zeroizing<String>,
    tree: Tree,
}

/// Where the recording goes: only to this process on this computer.
pub(in crate::model_address) struct Speech {
    pub port: u16,
    pub key: Zeroizing<String>,
    pub tree: RuntimeTree,
}

fn a_word(reason: &str) -> bool {
    (1..=40).contains(&reason.len()) && reason.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
}

fn valid(server: &Server) -> bool {
    server.runtime == RUNTIME
        && (41000..42000).contains(&server.port)
        && base64::engine::general_purpose::STANDARD
            .decode(server.key.as_bytes())
            .map(Zeroizing::new)
            .is_ok_and(|key| key.len() == 32)
}

pub(in crate::model_address) fn read(folder: &Path) -> Result<Speech, NotReady> {
    let bytes = private_bytes(folder, FILE).map_err(|_| NotReady::NoAnswer)?;
    let published: Published = serde_json::from_slice(&bytes).map_err(|_| NotReady::NoAnswer)?;
    if published.version != VERSION {
        return Err(NotReady::NoAnswer);
    }
    let job = published.speech;
    match (job.state.as_str(), job.reason, job.server) {
        ("ready", None, Some(server)) if valid(&server) => Ok(Speech {
            port: server.port,
            key: server.key,
            tree: runtime_tree(server.tree),
        }),
        ("off", None, None) => Err(NotReady::Off),
        ("loading", None, None) => Err(NotReady::Loading),
        ("stopped", Some(reason), None) if a_word(&reason) => Err(NotReady::Stopped(reason)),
        _ => Err(NotReady::NoAnswer),
    }
}
