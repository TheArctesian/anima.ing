//! The answers of the hub as the facts of a brief.

use chrono::{DateTime, SecondsFormat, Utc};
use problem_brief::{Beat, Change, Device, Disk, Event, Peer, PeerCheck, Reading, Series, State};
use serde_json::Value;

use super::documents::{brief_device, brief_peers};
use crate::checks::read::documents::check_heartbeats;
use crate::events::audit::NOT_RECORDED;
use crate::events::documents::{audit_list, event_list};
use crate::output::text::enum_name;

/// The state that a K1 `Status` names; each query has its own Rust type for it.
fn state<S: serde::Serialize>(status: &S) -> State {
    match enum_name(status).as_str() {
        "UP" => State::Up,
        "DOWN" => State::Down,
        "DEGRADED" => State::Degraded,
        "MAINTENANCE" => State::Maintenance,
        _ => State::Unknown,
    }
}

pub(super) fn check_state(status: &brief_device::Status) -> State {
    state(status)
}

pub(super) fn check_kind(kind: &brief_device::CheckType) -> String {
    enum_name(kind)
}

fn at(text: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(text)
        .ok()
        .map(|at| at.with_timezone(&Utc))
}

pub(super) fn rfc3339(at: DateTime<Utc>) -> String {
    at.to_rfc3339_opts(SecondsFormat::Secs, true)
}

pub(super) fn is_before(text: &str, from: DateTime<Utc>) -> bool {
    at(text).is_some_and(|at| at < from)
}

pub(super) fn device(device: &brief_device::BriefDeviceDevice) -> Device {
    let stale = matches!(device.metrics_source, brief_device::MetricsSource::DAEMON)
        && device.metrics_stale;
    let last = device
        .readings
        .as_ref()
        .and_then(|readings| at(&readings.at));
    let expected = device.expected_offline_until.as_deref().and_then(at);
    Device {
        id: device.id.clone(),
        name: device.name.clone(),
        kind: device.kind.clone(),
        os: enum_name(&device.os),
        state: state(&device.status),
        silence: (stale && expected.is_none()).then_some(last),
        disk: device.readings.as_ref().and_then(|readings| {
            Some(Disk {
                mount: readings.disk_mount.clone()?,
                percent: readings.disk_percent?,
            })
        }),
        expected_offline_until: expected,
    }
}

/// `None` for a metric in bytes whose share in percent is a series of its own.
pub(super) fn series(series: &brief_device::BriefDeviceDeviceMetrics) -> Option<Series> {
    let name = enum_name(&series.kind);
    let unit = match name.as_str() {
        "MEMORY_BYTES" | "DISK_BYTES" | "VRAM_BYTES" => return None,
        name if name.ends_with("_PERCENT") => "%",
        name if name.ends_with("_BYTES") => "B",
        name if name.ends_with("_BPS") => "B/s",
        name if name.ends_with("_SECONDS") => "s",
        name if name.ends_with("_C") => "°C",
        name if name.ends_with("_W") => "W",
        _ => "",
    };
    Some(Series {
        name,
        label: series.label.clone(),
        unit: unit.to_owned(),
        readings: (series.points.iter())
            .filter_map(|point| {
                Some(Reading {
                    at: at(&point.at)?,
                    value: point.value,
                })
            })
            .collect(),
    })
}

pub(super) fn peer(peer: &brief_peers::BriefPeersDevicesEdgesNode) -> Peer {
    Peer {
        id: peer.id.clone(),
        name: peer.name.clone(),
        state: state(&peer.status),
        checks: (peer.checks.iter())
            .filter(|check| !check.paused)
            .map(|check| PeerCheck {
                name: check.name.clone(),
                state: state(&check.status),
                parent_device: check.parent.as_ref().map(|parent| parent.device.id.clone()),
            })
            .collect(),
    }
}

pub(super) fn beat(
    beat: &check_heartbeats::CheckHeartbeatsCheckHeartbeatsEdgesNode,
) -> Option<Beat> {
    Some(Beat {
        at: at(&beat.at)?,
        state: state(&beat.status),
        message: beat.message.clone(),
    })
}

pub(super) fn event(event: &event_list::EventListEventsEdgesNode) -> Option<Event> {
    Some(Event {
        at: at(&event.at)?,
        severity: enum_name(&event.severity),
        message: event.message.clone(),
    })
}

/// The entry as a change, when it is not older than `from` and its target or the device in its
/// record is one of `targets`.
pub(super) fn change(
    entry: &audit_list::AuditListAuditEdgesNode,
    targets: &[&str],
    from: DateTime<Utc>,
) -> Option<Change> {
    let at = at(&entry.at).filter(|at| *at >= from)?;
    let device = entry.change.get("deviceId").and_then(Value::as_str);
    let about = |id: &str| targets.contains(&id);
    if !about(&entry.target_id) && !device.is_some_and(about) {
        return None;
    }
    let kind = (entry.actor_kind.as_ref()).map_or_else(|| NOT_RECORDED.to_owned(), enum_name);
    let key = entry.api_key_name.as_deref();
    let actor = key.map_or_else(|| kind.clone(), |key| format!("{kind} (key {key})"));
    Some(Change {
        at,
        actor,
        action: format!("{} {}", entry.action, entry.target_type),
        detail: detail(&entry.change),
    })
}

/// The command that ran, or the changed fields. The device is the subject of the brief, so its
/// own ID and name are left out; the ID of a session would make each of its entries different.
fn detail(change: &Value) -> String {
    if let Some(command) = change.get("command").and_then(Value::as_str) {
        return format!("command {command}");
    }
    let Some(fields) = change.as_object() else {
        return String::new();
    };
    fields
        .iter()
        .filter(|(name, _)| !matches!(name.as_str(), "deviceId" | "deviceName" | "sessionId"))
        .map(|(name, value)| match value {
            Value::String(text) => format!("{name}={text}"),
            other => format!("{name}={other}"),
        })
        .collect::<Vec<_>>()
        .join(", ")
}
