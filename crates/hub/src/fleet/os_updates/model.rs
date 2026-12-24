//! The report of the Anima OS updater of a device, as K1 serves it (R-905; AOS-026, AOS-034,
//! AOS-046; K8 Section 4 `osUpdate`). Each value is a fixed code, a release or a time.

#![expect(
    clippy::unused_async_trait_impl,
    reason = "async-graphql Enum and SimpleObject derive async trait implementations"
)]

use async_graphql::{Enum, SimpleObject};
use chrono::{DateTime, Utc};
use daemon_core::wire;

/// The newest report of a device (K8 Section 4 `osUpdate`).
#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct DeviceOsUpdate {
    /// The installed release: 14 digits, the UTC time of the release.
    pub release: Option<String>,
    pub staged: Option<String>,
    pub channel: Option<OsUpdateChannel>,
    pub checked_at: Option<DateTime<Utc>>,
    pub boot: OsBootState,
    pub hub_confirmed: Option<bool>,
    pub last: Option<OsUpdateOutcome>,
    pub unattended: Option<OsUnattended>,
    pub restart: Option<OsRestartNotice>,
    /// When the hub received the batch of this report.
    pub received_at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum OsUpdateChannel {
    Stable,
    Preview,
    Nightly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum OsBootState {
    Current,
    Fallback,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct OsUpdateOutcome {
    pub version: String,
    pub result: OsUpdateResult,
    pub at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum OsUpdateResult {
    Current,
    RolledBack,
    Refused,
    Held,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct OsUnattended {
    pub enabled: bool,
    pub window: Option<OsUpdateWindow>,
    pub waiting_on: Option<Vec<OsRestartHold>>,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct OsUpdateWindow {
    /// `HH:MM` in device time.
    pub start: String,
    pub minutes: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum OsRestartHold {
    Job,
    Agent,
    Build,
    Upload,
    Container,
    Session,
    Reservation,
    Window,
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct OsRestartNotice {
    pub reason: OsRestartReason,
    pub deadline: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum)]
pub enum OsRestartReason {
    Update,
    Planned,
    Shutdown,
}

/// One entry of the update history of a device (AOS-034).
#[derive(Clone, Debug, PartialEq, Eq, SimpleObject)]
pub struct OsUpdateHistoryEntry {
    /// When the device reached the result, by its clock.
    pub at: DateTime<Utc>,
    pub version: String,
    pub result: OsUpdateResult,
    /// The installed release before it; null when the hub did not know one.
    pub previous: Option<String>,
    /// When the hub recorded the entry.
    pub recorded_at: DateTime<Utc>,
}

impl OsUpdateResult {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Current => "current",
            Self::RolledBack => "rolled_back",
            Self::Refused => "refused",
            Self::Held => "held",
            Self::Failed => "failed",
        }
    }

    /// The result of a K2 word; `failed` for any other text.
    #[must_use]
    pub fn parse(text: &str) -> Self {
        match text {
            "current" => Self::Current,
            "rolled_back" => Self::RolledBack,
            "refused" => Self::Refused,
            "held" => Self::Held,
            _ => Self::Failed,
        }
    }
}

impl From<wire::OsUpdateResult> for OsUpdateResult {
    fn from(result: wire::OsUpdateResult) -> Self {
        match result {
            wire::OsUpdateResult::Current => Self::Current,
            wire::OsUpdateResult::RolledBack => Self::RolledBack,
            wire::OsUpdateResult::Refused => Self::Refused,
            wire::OsUpdateResult::Held => Self::Held,
            wire::OsUpdateResult::Failed => Self::Failed,
        }
    }
}

impl From<wire::OsChannel> for OsUpdateChannel {
    fn from(channel: wire::OsChannel) -> Self {
        match channel {
            wire::OsChannel::Stable => Self::Stable,
            wire::OsChannel::Preview => Self::Preview,
            wire::OsChannel::Nightly => Self::Nightly,
        }
    }
}

impl From<wire::BootState> for OsBootState {
    fn from(boot: wire::BootState) -> Self {
        match boot {
            wire::BootState::Current => Self::Current,
            wire::BootState::Fallback => Self::Fallback,
            wire::BootState::Unknown => Self::Unknown,
        }
    }
}

impl From<wire::RestartHold> for OsRestartHold {
    fn from(hold: wire::RestartHold) -> Self {
        match hold {
            wire::RestartHold::Job => Self::Job,
            wire::RestartHold::Agent => Self::Agent,
            wire::RestartHold::Build => Self::Build,
            wire::RestartHold::Upload => Self::Upload,
            wire::RestartHold::Container => Self::Container,
            wire::RestartHold::Session => Self::Session,
            wire::RestartHold::Reservation => Self::Reservation,
            wire::RestartHold::Window => Self::Window,
            wire::RestartHold::Other => Self::Other,
        }
    }
}

impl From<wire::RestartReason> for OsRestartReason {
    fn from(reason: wire::RestartReason) -> Self {
        match reason {
            wire::RestartReason::Update => Self::Update,
            wire::RestartReason::Planned => Self::Planned,
            wire::RestartReason::Shutdown => Self::Shutdown,
        }
    }
}
