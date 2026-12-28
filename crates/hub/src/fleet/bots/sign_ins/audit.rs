//! The audit entries of the sign-ins that the hub keeps (Section 6.15.1 of agent-threads.md): the
//! program, the node, the cause and the revision; never the sign-in, its path or its account
//! (LOG-007).

use serde_json::json;

use super::{CopiedSignIn, Removal};
use crate::{
    fleet::{
        bots::model::Program,
        events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
    },
    ids::DeviceId,
};

/// The node of the copy, or the setting of the hub for a sign-in that the hub made itself.
fn target(device: Option<DeviceId>) -> AuditTarget {
    device.map_or(
        AuditTarget::Setting("bots.hub.sign_ins"),
        AuditTarget::Device,
    )
}

fn named(device: Option<DeviceId>) -> Option<String> {
    device.map(|device| device.to_string())
}

/// `agent.sign_in.create`: the hub signed in to the program itself (K12 Section 8.4); the program
/// and the revision. The trail names the person.
#[must_use]
pub fn made_entry(made: &CopiedSignIn) -> TrailEntry {
    TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message: format!("The hub signed in to {}.", made.program.as_str()),
        action: AuditAction::Create,
        target: target(made.device),
        change: json!({
            "action": "agent.sign_in.create",
            "program": made.program.as_str(),
            "revision": made.copy,
        }),
    }
}

/// `agent.sign_in.refresh`: the program, the node and the new revision; never a byte of the
/// sign-in (K12 Section 8.2).
#[must_use]
pub fn refreshed_entry(program: Program, (device, copy): (Option<DeviceId>, u64)) -> TrailEntry {
    TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message: format!(
            "The hub kept the refreshed sign-in of {} from a run.",
            program.as_str()
        ),
        action: AuditAction::Update,
        target: target(device),
        change: json!({
            "action": "agent.sign_in.refresh",
            "program": program.as_str(),
            "deviceId": named(device),
            "revision": copy,
        }),
    }
}

fn entry(
    copy: &CopiedSignIn,
    (action, name): (AuditAction, &str),
    message: String,
    cause: &str,
) -> TrailEntry {
    TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message,
        action,
        target: target(copy.device),
        change: json!({
            "action": name,
            "program": copy.program.as_str(),
            "deviceId": named(copy.device),
            "cause": cause,
        }),
    }
}

/// `agent.sign_in.copy`: the program, the node and the cause; never the sign-in, its path or its
/// account (Section 6.15.1).
#[must_use]
pub fn copied_entry(copy: &CopiedSignIn) -> TrailEntry {
    let message = format!(
        "The hub copied the sign-in of {} from a node.",
        copy.program.as_str()
    );
    entry(
        copy,
        (AuditAction::Create, "agent.sign_in.copy"),
        message,
        "person",
    )
}

/// `agent.sign_in.remove`: the program, the node and the cause.
#[must_use]
pub fn removed_entry(copy: &CopiedSignIn, cause: Removal) -> TrailEntry {
    let message = format!(
        "The hub deleted its copy of the sign-in of {}.",
        copy.program.as_str()
    );
    entry(
        copy,
        (AuditAction::Delete, "agent.sign_in.remove"),
        message,
        cause.as_str(),
    )
}
