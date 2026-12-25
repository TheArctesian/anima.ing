//! What the caller read from the hub.

use chrono::{DateTime, Utc};
use serde::Serialize;

/// The state of a check or a device (K1 `Status`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum State {
    Up,
    Down,
    Degraded,
    Maintenance,
    Unknown,
}

impl State {
    #[must_use]
    pub const fn is_problem(self) -> bool {
        matches!(self, Self::Down | Self::Degraded)
    }

    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Up => "Up",
            Self::Down => "Down",
            Self::Degraded => "Degraded",
            Self::Maintenance => "in maintenance",
            Self::Unknown => "Unknown",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Facts {
    pub device: Device,
    /// The checks of the device that are a problem now.
    pub checks: Vec<Check>,
    pub metrics: Vec<Series>,
    /// Each device of the hub, also this one.
    pub peers: Vec<Peer>,
    pub events: Vec<Event>,
    pub changes: Vec<Change>,
    /// What the caller could not read, one sentence each.
    pub gaps: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct Device {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub os: String,
    pub state: State,
    /// The daemon of the device stopped sending: when it last sent, if the hub knows.
    pub silence: Option<Option<DateTime<Utc>>>,
    /// The fullest disk, now.
    pub disk: Option<Disk>,
    /// The device said that it restarts, and is back before this time (MW-005).
    pub expected_offline_until: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Disk {
    pub mount: String,
    pub percent: f64,
}

#[derive(Clone, Debug)]
pub struct Check {
    pub name: String,
    pub kind: String,
    pub state: State,
    /// Newest first.
    pub beats: Vec<Beat>,
}

#[derive(Clone, Debug)]
pub struct Beat {
    pub at: DateTime<Utc>,
    pub state: State,
    pub message: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Series {
    pub name: String,
    pub label: String,
    pub unit: String,
    pub readings: Vec<Reading>,
}

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub at: DateTime<Utc>,
    pub value: f64,
}

#[derive(Clone, Debug)]
pub struct Peer {
    pub id: String,
    pub name: String,
    pub state: State,
    pub checks: Vec<PeerCheck>,
}

#[derive(Clone, Debug)]
pub struct PeerCheck {
    pub name: String,
    pub state: State,
    /// The device of the check that this check depends on.
    pub parent_device: Option<String>,
}

/// An entry of the event log about the device.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Event {
    pub at: DateTime<Utc>,
    pub severity: String,
    pub message: String,
}

/// An audit entry about the device.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Change {
    pub at: DateTime<Utc>,
    pub actor: String,
    pub action: String,
    /// What changed, or the command that ran.
    pub detail: String,
}
