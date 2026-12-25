//! What voice control keeps in the state folder: the last policy of the hub, the reason that it waits for a
//! person, and the copy that passed the probe.

use std::path::Path;

use daemon_core::model_work::order::Parameters;
use daemon_core::model_work::voice::published::Reason;
use daemon_core::model_work::voice::standing::Standing;
use daemon_core::model_work::voice::switch::Agreed;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::model::folders::{read_private, remove_private, write_private};
use crate::model::load;

const FOLDER: &str = "voice";
const MAX_BYTES: u64 = 16 << 10;

const POLICY: &str = "policy.json";
const HALT: &str = "halt.json";
const CHECKED: &str = "checked.json";

fn read<T: DeserializeOwned>(state: &Path, name: &str) -> Option<T> {
    let bytes = read_private(state, FOLDER, name, MAX_BYTES).ok()?;
    serde_json::from_slice(&bytes).ok()
}

fn write(state: &Path, name: &str, value: &impl Serialize) {
    let written = serde_json::to_vec(value)
        .map_err(std::io::Error::other)
        .and_then(|text| write_private(state, FOLDER, name, &text));
    if let Err(error) = written {
        crate::report::model_folder_failed(&error);
    }
}

fn remove(state: &Path, name: &str) {
    if let Err(error) = remove_private(state, FOLDER, name)
        && error.kind() != std::io::ErrorKind::NotFound
    {
        crate::report::model_folder_failed(&error);
    }
}

/// The last answer of the hub, for this hub and this device only.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct KeptPolicy {
    origin: String,
    device: Uuid,
    policy: Standing,
}

pub fn policy(state: &Path, (origin, device): (&str, Uuid)) -> Option<Standing> {
    read::<KeptPolicy>(state, POLICY)
        .filter(|kept| kept.origin == origin && kept.device == device && kept.policy.holds())
        .map(|kept| kept.policy)
}

pub fn keep_policy(state: &Path, (origin, device): (&str, Uuid), policy: Standing) {
    let kept = KeptPolicy {
        origin: origin.to_owned(),
        device,
        policy,
    };
    write(state, POLICY, &kept);
}

pub fn forget_policy(state: &Path) {
    remove(state, POLICY);
}

/// Voice control does not load by itself until a person turns it on again, or the runtime changes.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Halt {
    /// The stamp of the switch when it stopped.
    pub stamp: String,
    pub reason: Reason,
    /// The runtime that failed; `None` when no runtime can help.
    pub release: Option<String>,
}

pub fn halt(state: &Path) -> Option<Halt> {
    read(state, HALT)
}

pub fn keep_halt(state: &Path, halt: &Halt) {
    write(state, HALT, halt);
}

pub fn end_halt(state: &Path) {
    remove(state, HALT);
}

/// The copy that answered the probe, on one runtime with these files (CMP-006).
#[derive(PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checked {
    pub release: String,
    pub agreed: Agreed,
}

pub fn is_checked(state: &Path, checked: &Checked) -> bool {
    read::<Checked>(state, CHECKED).is_some_and(|kept| kept == *checked)
}

pub fn keep_checked(state: &Path, checked: &Checked) {
    write(state, CHECKED, checked);
}

/// An order of the hub about the voice copy, before it runs: one that takes the copy away stops voice control, and a
/// load of the copy starts it again (Section 3).
pub async fn heard(state: &Path, loads: &load::Shared, (device, order): (Uuid, &Parameters)) {
    let Some(named) = loads.named_voice().await else {
        return;
    };
    match order {
        Parameters::Unload { copy, .. } | Parameters::CopyDelete { copy }
            if *copy != named.copy => {}
        Parameters::Stop { server } if *server != device => {}
        Parameters::Unload { .. } | Parameters::CopyDelete { .. } | Parameters::Stop { .. } => {
            let halt = Halt {
                stamp: named.stamp,
                reason: Reason::StoppedByHub,
                release: None,
            };
            keep_halt(state, &halt);
        }
        Parameters::Load { copy, .. }
            if *copy == named.copy
                && halt(state).is_some_and(|halt| halt.reason == Reason::StoppedByHub) =>
        {
            end_halt(state);
        }
        _ => {}
    }
}
