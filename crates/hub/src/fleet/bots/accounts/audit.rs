//! The audit entries of the accounts: the program, the identifier of the account, its kind and the
//! revision of its value; never a value, a path or the label, which the person wrote (LOG-007).

use serde_json::json;

use super::{Kind, Program};
use crate::{
    fleet::events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
    ids::{AgentAccountId, DeviceId},
};

/// What happened to an account.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    /// `agent.account.add`: a new account with its first value.
    Added,
    /// `agent.account.sign_in`: a new value for an account that exists.
    SignedIn,
    /// `agent.account.rename`.
    Renamed,
    /// `agent.account.default`.
    MadeDefault,
    /// `agent.account.remove`: the account and its value.
    Removed,
    /// `agent.account.test`: a caller started a test.
    Tested,
    /// `agent.account.refused`: the vendor refused it, and it needs a new sign-in.
    Refused,
}

impl Change {
    const fn words(self) -> (AuditAction, &'static str, &'static str) {
        match self {
            Self::Added => (
                AuditAction::Create,
                "agent.account.add",
                "The hub added an account of",
            ),
            Self::SignedIn => (
                AuditAction::Update,
                "agent.account.sign_in",
                "The hub kept a new sign-in for an account of",
            ),
            Self::Renamed => (
                AuditAction::Update,
                "agent.account.rename",
                "The label changed of an account of",
            ),
            Self::MadeDefault => (
                AuditAction::Update,
                "agent.account.default",
                "The default account changed of",
            ),
            Self::Removed => (
                AuditAction::Delete,
                "agent.account.remove",
                "The hub deleted an account of",
            ),
            Self::Tested => (
                AuditAction::Start,
                "agent.account.test",
                "A test started of an account of",
            ),
            Self::Refused => (
                AuditAction::Update,
                "agent.account.refused",
                "The vendor refused an account of",
            ),
        }
    }
}

/// The entry of `change`; `copy` is the revision of the value that it wrote or deleted.
#[must_use]
pub fn entry(
    change: Change,
    (id, program): (AgentAccountId, Program),
    (kind, device): (Kind, Option<DeviceId>),
    copy: Option<u64>,
) -> TrailEntry {
    let (action, name, words) = change.words();
    TrailEntry {
        source: Source::Hub,
        severity: match change {
            Change::Refused => Severity::Warning,
            _ => Severity::Info,
        },
        device: None,
        message: format!("{words} {}.", program.as_str()),
        action,
        target: device.map_or(
            AuditTarget::Setting("bots.hub.sign_ins"),
            AuditTarget::Device,
        ),
        change: json!({
            "action": name,
            "program": program.as_str(),
            "accountId": id.to_string(),
            "kind": kind.as_str(),
            "deviceId": device.map(|device| device.to_string()),
            "revision": copy,
        }),
    }
}
