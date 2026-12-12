//! What a route mutation leaves behind: one audit entry and one event, written in the
//! mutation's own transaction (LOG-004, LOG-005). The audit target is the device of the route.
//! A `change` names the route, the name, the application and the port; never the token of the
//! proof (LOG-007).

use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    fleet::{
        devices::Device,
        events::{AuditAction, AuditTarget, Severity, Source, TrailEntry},
    },
    ids::DeviceId,
    work::routes::{Route, proof::Proof},
};

fn fields(route: &Route) -> Value {
    json!({
        "routeId": route.id.to_string(),
        "name": route.name.as_str(),
        "applicationId": route.application.to_string(),
        "kind": route.kind.as_str(),
        "access": route.access.as_str(),
        "port": route.port,
        "listenPort": route.listen_port,
        "redirectTo": route.redirect_to,
        "protocol": route.protocol,
    })
}

fn entry(
    (device, name): (DeviceId, &str),
    action: AuditAction,
    message: String,
    change: Value,
) -> TrailEntry {
    TrailEntry {
        source: Source::Device,
        severity: Severity::Info,
        device: Some((device, name.to_owned())),
        message,
        action,
        target: AuditTarget::Device(device),
        change,
    }
}

pub(in crate::work) fn added(route: &Route, device: &Device) -> TrailEntry {
    entry(
        (device.id, device.name.as_str()),
        AuditAction::Create,
        format!("Public name {} added; it waits for its proof.", route.name),
        fields(route),
    )
}

pub(super) fn checked(route: &Route, device: &Device) -> TrailEntry {
    let state = match route.proof {
        Proof::Waiting => "not proven yet",
        Proof::Proven => "proven",
        Proof::Lost => "lost",
    };
    let mut change = fields(route);
    change["proof"] = json!(state);
    change["failedReads"] = json!(route.failed_reads);
    entry(
        (device.id, device.name.as_str()),
        AuditAction::Update,
        format!("Public name {} checked: {state}.", route.name),
        change,
    )
}

/// The removal names what it took away: the same fields as the addition (LOG-005).
pub(super) fn removed(route: &Route, device: &Device) -> TrailEntry {
    entry(
        (device.id, device.name.as_str()),
        AuditAction::Delete,
        format!("Name {} ({}) removed.", route.name, route.access.as_str()),
        fields(route),
    )
}

/// H113 adds the exact review reference and retains only the redirect hostname in this audit.
pub(in crate::work) fn reviewed_removed(
    route: &Route,
    (device_name, redirect_host): (&str, Option<&str>),
    (request, revision): (Uuid, i32),
) -> TrailEntry {
    let mut change = fields(route);
    if let Some(fields) = change.as_object_mut() {
        fields.remove("redirectTo");
    }
    if let Some(redirect_host) = redirect_host {
        change["redirectHost"] = json!(redirect_host);
    }
    change["hostingRequestId"] = json!(request);
    change["revision"] = json!(revision);
    entry(
        (route.device, device_name),
        AuditAction::Delete,
        format!("Name {} ({}) removed.", route.name, route.access.as_str()),
        change,
    )
}
