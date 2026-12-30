//! What the updater says about the installed system. Its files stay as they are.
use super::shape::{Boot, Job, JobState, Updates, plain};
use crate::linux::{Error, Result, command};
use serde_json::Value;

use super::readings::percent;

const MOST_VERSION: usize = 64;
const MOST_STEP: usize = 48;

pub async fn status() -> Result<Value> {
    let mut reply = command::json_reply("anima-os-update", &["remote-status"], 10).await?;
    if reply["ok"] != true || !reply["value"].is_object() {
        return Err(Error::Refused("The update status is unavailable."));
    }
    Ok(reply["value"].take())
}

/// `None` when the updater gives a phase that this version does not know.
pub fn updates(status: &Value) -> Option<Updates> {
    let boot = match status["phase"].as_str()? {
        "idle" | "current" | "staged" | "withdrawn" => Boot::Current,
        "rolled-back" => Boot::Fallback,
        "booting" => Boot::Unknown,
        _ => return None,
    };
    let version = |value: &Value| value.as_str().and_then(|text| plain(text, MOST_VERSION));
    let phase = status["phase"].as_str();
    Some(Updates {
        installed: version(&status["installedVersion"]).or_else(|| {
            let current = phase == Some("current");
            current.then(|| version(&status["version"])).flatten()
        }),
        staged: (phase == Some("staged"))
            .then(|| version(&status["version"]))
            .flatten(),
        // The updater does not record when it last looked for a release.
        checked_at: None,
        boot,
    })
}

/// The update as one job, while it runs or after it stopped before its end.
pub fn job(status: &Value) -> Option<Job> {
    let operation = &status["operation"];
    let phase = operation["phase"].as_str();
    let units = status["remote"]["jobs"].as_object();
    let unit = |states: &[&str]| {
        let mut units = units.into_iter().flat_map(serde_json::Map::values);
        units.any(|state| state.as_str().is_some_and(|state| states.contains(&state)))
    };
    let state = match phase {
        Some("interrupted") => JobState::Interrupted,
        Some(_) => JobState::Running,
        None if unit(&["active", "activating"]) => JobState::Running,
        None if unit(&["failed"]) => JobState::Failed,
        None => return None,
    };
    let running = state == JobState::Running;
    let amounts = operation["bytes"]
        .as_u64()
        .zip(operation["totalBytes"].as_u64());
    Some(Job {
        id: "os-update".to_owned(),
        kind: "os_update".to_owned(),
        subject: None,
        state,
        step: phase
            .filter(|phase| running && step(phase))
            .map(str::to_owned),
        percent: amounts
            .filter(|_| running)
            .and_then(|(done, total)| percent(done, total)),
        since: None,
    })
}

fn step(phase: &str) -> bool {
    (1..=MOST_STEP).contains(&phase.len())
        && phase.starts_with(|first: char| first.is_ascii_lowercase())
        && phase
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte == b'-')
}
