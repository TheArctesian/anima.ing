//! The audit entry of a reveal of the model key: it names the version and never the value
//! (LOG-007).

use serde_json::json;

use crate::{
    fleet::{
        credentials::operational::MODEL_KEY_NAME,
        events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
    },
    ids::OperationalKeyId,
};

pub(super) fn revealed(key: OperationalKeyId, version: i32) -> TrailEntry {
    TrailEntry {
        source: Source::Hub,
        severity: Severity::Info,
        device: None,
        message: format!("The model key, version {version}, was revealed to the operator."),
        action: AuditAction::Reveal,
        target: AuditTarget::OperationalKey(key),
        change: json!({ "name": MODEL_KEY_NAME, "version": version }),
    }
}
