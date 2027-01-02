//! What the other drive can start, in `/persist/anima-drives/boot-copy.json`.
use crate::{Result, feed, state};
use serde_json::{Value, json};
use std::{fs, io, os::unix::fs::DirBuilderExt as _, path::Path};

const DIRECTORY: &str = "/persist/anima-drives";
const RECORD: &str = "/persist/anima-drives/boot-copy.json";

/// `state` is `current` or `stale`; `copied` is the system of the last full copy.
pub(super) fn save(state: &str, copied: Option<&str>) -> Result<()> {
    fs::DirBuilder::new()
        .mode(0o700)
        .recursive(true)
        .create(DIRECTORY)?;
    let value = json!({
        "schema": 1, "state": state, "copied": copied, "at": chrono::Utc::now().to_rfc3339(),
    });
    state::atomic(Path::new(RECORD), &serde_json::to_vec(&value)?)
}

/// On one drive there is no copy to speak of.
pub(super) fn clear() -> Result<()> {
    match fs::remove_file(RECORD) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}

/// The system that the other drive can start. An unreadable record names none.
pub fn copied() -> Option<String> {
    let bytes = state::read_bounded(Path::new(RECORD), 65536).ok()?;
    let value: Value = serde_json::from_slice(&bytes).ok()?;
    value["copied"]
        .as_str()
        .filter(|system| feed::valid_system(system))
        .map(str::to_owned)
}
