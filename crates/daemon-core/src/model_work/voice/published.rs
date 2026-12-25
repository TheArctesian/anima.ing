//! The file `voice.json` (Section 5): where the voice program finds each model, or why it does not.

use serde::{Deserialize, Serialize};

use super::standing::{Refused, Stop};
use crate::model_work::cause::Cause;

pub const FILE: &str = "voice.json";
pub const VERSION: u8 = 1;

/// Why a voice model that is switched on does not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reason {
    SwitchOff,
    OffInHub,
    Maintenance,
    QuietHours,
    PolicyUnknown,
    StoppedByHub,
    MemoryBusy,
    MemoryShare,
    CopyMissing,
    CopyChanged,
    RuntimeMissing,
    Isolation,
    ProbeFailed,
    LoadFailed,
}

impl Reason {
    /// The daemon does not try again by itself: a person turns voice models on again, or the runtime changes.
    #[must_use]
    pub const fn waits_for_a_person(self) -> bool {
        matches!(self, Self::CopyChanged | Self::ProbeFailed)
    }
}

impl From<Stop> for Reason {
    fn from(stop: Stop) -> Self {
        match stop {
            Stop::Refused(Refused::OffInHub) => Self::OffInHub,
            Stop::Refused(Refused::Maintenance) => Self::Maintenance,
            Stop::QuietHours => Self::QuietHours,
        }
    }
}

impl From<Cause> for Reason {
    fn from(cause: Cause) -> Self {
        match cause {
            Cause::SwitchOff => Self::SwitchOff,
            Cause::MemoryBusy => Self::MemoryBusy,
            Cause::MemoryShare => Self::MemoryShare,
            Cause::CopyUnknown | Cause::CopyNotReady => Self::CopyMissing,
            Cause::RuntimeNotInstalled | Cause::RuntimeNotConfigured => Self::RuntimeMissing,
            Cause::IsolationFailed => Self::Isolation,
            Cause::ProbeFailed => Self::ProbeFailed,
            Cause::CopyChanged => Self::CopyChanged,
            _ => Self::LoadFailed,
        }
    }
}

/// What the voice program reads for one of the two jobs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Off,
    Loading,
    Ready,
    Stopped(Reason),
}

impl State {
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Loading => "loading",
            Self::Ready => "ready",
            Self::Stopped(_) => "stopped",
        }
    }

    #[must_use]
    pub const fn reason(self) -> Option<Reason> {
        match self {
            Self::Stopped(reason) => Some(reason),
            _ => None,
        }
    }
}
