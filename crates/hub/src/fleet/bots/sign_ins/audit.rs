//! The audit entries of what happens to a sign-in with no act of the person on its account: a refresh
//! by a run, and the end of a copy with its node (Section 6.15.1 of agent-threads.md). They name the
//! program, the account of the hub, the node, the cause and the revision; never the sign-in, its path
//! or its name at the vendor (LOG-007). The acts of the person are `agent.account.*`
//! ([`crate::fleet::bots::accounts`]).

use serde_json::json;

use super::{CopiedSignIn, Removal};
use crate::{
    fleet::{
        bots::model::Program,
        events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
    },
    ids::{AgentAccountId, DeviceId},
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

/// `agent.sign_in.refresh`: the program, the node and the new revision; never a byte of the
/// sign-in (K12 Section 8.2).
#[must_use]
pub fn refreshed_entry(
    (account, program): (AgentAccountId, Program),
    (device, copy): (Option<DeviceId>, u64),
) -> TrailEntry {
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
            "accountId": account.to_string(),
            "deviceId": named(device),
            "revision": copy,
        }),
    }
}

/// `agent.sign_in.remove`: the program, the account, the node and the cause. The account stays.
#[must_use]
pub fn removed_entry(copy: &CopiedSignIn, cause: Removal) -> TrailEntry {
    TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message: format!(
            "The hub deleted its copy of the sign-in of {}.",
            copy.program.as_str()
        ),
        action: AuditAction::Delete,
        target: target(copy.device),
        change: json!({
            "action": "agent.sign_in.remove",
            "program": copy.program.as_str(),
            "accountId": copy.account.to_string(),
            "deviceId": named(copy.device),
            "cause": cause.as_str(),
        }),
    }
}
