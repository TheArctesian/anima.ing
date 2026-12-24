//! Unattended activation (OS5-A2): inside the device's window, with no live session and no work
//! that holds the restart, restart into the verified staged update with no person (AOS-016,
//! Decision 27, ROL-059). A held restart is deferred and reported, never forced (AOS-046). The
//! gate after the restart decides (AOS-026); a release that fell back is never tried again here.
mod policy;
mod sessions;

use crate::{Error, Result, quarantine, state, update, window};
use anima_os_maintenance::{drain_record, update_window::now};
use chrono::{Local, Offset as _, TimeZone as _};
use policy::{Image, Moment, Owner, Policy};
use serde_json::{Value, json};
use std::path::Path;

const IMAGE: &str = "/etc/anima/unattended-update.json";
const OWNER: &str = "/persist/anima-updates/unattended.json";
const RECEIPT: &str = "/persist/anima-updates/unattended-attempt.json";

pub async fn dispatch(args: &[String]) -> Option<Result<Value>> {
    Some(match args {
        [action] if action == "unattended" => run().await,
        [action, choice] if action == "unattended" && matches!(choice.as_str(), "on" | "off") => {
            set(choice == "on")
        }
        _ => return None,
    })
}

/// One attempt; the timer runs it every few minutes. The outcome is kept for the status.
async fn run() -> Result<Value> {
    state::prepare()?;
    let observed_at = now()?;
    let mut outcome = attempt(observed_at).await?;
    outcome["at"] = json!(observed_at);
    state::atomic(Path::new(RECEIPT), &serde_json::to_vec(&outcome)?)?;
    Ok(outcome)
}

async fn attempt(observed_at: u64) -> Result<Value> {
    let Some(policy) = in_force()? else {
        return Ok(json!({"phase":"off","reason":"no-policy"}));
    };
    if !policy.enabled {
        return Ok(json!({"phase":"off"}));
    }
    let staged = state::read()?;
    let Some(version) = staged["version"]
        .as_str()
        .filter(|_| staged["phase"] == "staged")
    else {
        return Ok(json!({"phase":"nothing-staged"}));
    };
    let version = version.to_owned();
    if quarantine::holds(&version)? {
        return Ok(json!({"phase":"held","reason":"previous-rollback","version":version}));
    }
    let closes_at = match policy::moment(&policy.window, observed_at, local_offset(observed_at)) {
        None => return Ok(json!({"phase":"off","reason":"invalid-window"})),
        Some(Moment::Closed { opens_at }) => {
            return Ok(json!({"phase":"waiting-for-window","version":version,"opensAt":opens_at}));
        }
        Some(Moment::Open { closes_at }) => closes_at,
    };
    // The signed feed is read again before each activation; a withdrawn release is removed (AOS-027).
    match update::check().await {
        Err(error) => {
            return Ok(
                json!({"phase":"deferred","version":version,"closesAt":closes_at,"reason":error.to_string()}),
            );
        }
        Ok(checked) if !checked["stagedWithdrawn"].is_null() => {
            let _admission = anima_os_maintenance::Admission::configuration()?;
            let _lock = state::writer()?;
            update::withdrawal::withdraw(state::read()?).await?;
            return Ok(json!({"phase":"withdrawn","version":version}));
        }
        Ok(_) => {}
    }
    let ports = sessions::observe(&policy.session_ports)?;
    if !ports.is_empty() {
        let waiting: Vec<String> = ports
            .iter()
            .map(|port| format!("remote session on port {port}"))
            .collect();
        return Ok(
            json!({"phase":"waiting","version":version,"closesAt":closes_at,"waitingOn":waiting}),
        );
    }
    let window = window::unattended(closes_at).await?;
    restarted(&window, &version, closes_at, observed_at)
}

/// The outcome of the restart window: what it did, and the work that held it when it deferred.
fn restarted(window: &Value, version: &str, closes_at: u64, observed_at: u64) -> Result<Value> {
    let waiting = match window["phase"].as_str() {
        Some("deferred") => drain_record::DrainRecord::read()?
            .filter(|record| {
                record.last() == Some(drain_record::Phase::Reopened)
                    && record
                        .phases
                        .last()
                        .is_some_and(|step| step.at >= observed_at)
            })
            .map_or_else(Vec::new, |record| record.waiting_on),
        _ => Vec::new(),
    };
    let phase = match window["phase"].as_str() {
        Some("dispatching") => "restarting",
        Some("deferred") if !waiting.is_empty() => "waiting",
        Some("deferred" | "needs-review" | "changed") => "deferred",
        Some("scheduled") => "scheduled",
        _ => "waiting-for-window",
    };
    Ok(json!({
        "phase": phase, "version": version, "closesAt": closes_at,
        "waitingOn": waiting, "reason": window["reason"], "window": window,
    }))
}

/// Seconds east of UTC at `at` in the device's time zone.
fn local_offset(at: u64) -> i32 {
    i64::try_from(at)
        .ok()
        .and_then(|at| Local.timestamp_opt(at, 0).single())
        .map_or(0, |time| time.offset().fix().local_minus_utc())
}

/// The image's policy with the owner's choice over it. `None` when the image has no policy.
fn in_force() -> Result<Option<Policy>> {
    let image = match std::fs::canonicalize(IMAGE) {
        Ok(source) if source.starts_with("/nix/store") => {
            serde_json::from_slice::<Image>(&state::read_bounded(&source, 4096)?)?
        }
        Ok(_) => {
            return Err(Error::Refused(
                "The unattended update policy is not from the packaged system.",
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    Ok(Some(Policy::of(image, owner()?)))
}

fn owner() -> Result<Option<Owner>> {
    match state::read_bounded(Path::new(OWNER), 4096) {
        Ok(bytes) => {
            let owner: Owner = serde_json::from_slice(&bytes)?;
            let window_valid = owner.window.as_ref().is_none_or(policy::valid);
            if owner.schema != 1 || !window_valid {
                return Err(Error::Refused(
                    "The owner's unattended update setting is invalid.",
                ));
            }
            Ok(Some(owner))
        }
        Err(Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// The owner turns unattended activation on or off for this device; the choice survives updates.
fn set(enabled: bool) -> Result<Value> {
    state::prepare()?;
    let _lock = state::writer()?;
    let mut choice = owner()?.unwrap_or_default();
    choice.schema = 1;
    choice.enabled = Some(enabled);
    state::atomic(Path::new(OWNER), &serde_json::to_vec(&choice)?)?;
    Ok(json!({"enabled":enabled}))
}

/// The last attempt and the policy, for the status.
pub fn status() -> Value {
    let last = state::read_bounded(Path::new(RECEIPT), 65_536)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok());
    let enabled = in_force().map(|policy| policy.map(|policy| policy.enabled));
    json!({
        "enabled": enabled.as_ref().ok().copied().flatten(),
        "policyError": enabled.err().map(|error| error.to_string()),
        "last": last,
    })
}
