//! Local protocol between the enrolled daemon and the applications owner.
//!
//! Each frame is a big-endian 32-bit length followed by JSON. An item uses one
//! connection for inspection, the start decision, and the final result.
//! After `NeedsFiles`, an apply sends one length-prefixed Compose file and,
//! if the item names it, one length-prefixed environment file. Those two
//! frames contain the original bytes, including an optional empty file.
//! A failed apply can send one `Output` with the redacted end of the Docker output before its
//! `Failed` (contract K10 Section 7, container types). An apply that started as
//! `StartCancellableV1` sends `Starting` before the stop of its project, and may end as
//! `Cancelled` (Section 6.4.6, version 0.13).

mod adopted;
pub mod configuration;
pub mod reliability;

pub use adopted::{
    AdoptedList, AdoptedProject, MAX_ADOPTED_BYTES, MAX_ADOPTED_FILES, MAX_ADOPTED_PATH_BYTES,
    MAX_ADOPTED_PROJECTS,
};
use serde::{Deserialize, Serialize};

pub const SOCKET: &str = "/run/anima-applications/control.sock";
pub const MAX_ITEM_BYTES: usize = 16 * 1024;
pub const MAX_REQUEST_BYTES: usize = 6 * MAX_ITEM_BYTES + 1024;
pub const MAX_COMPOSE_BYTES: usize = 256 * 1024;
pub const MAX_ENVIRONMENT_BYTES: usize = 64 * 1024;
/// A reply holds at most an `Output`: its text, escaped as JSON, and the frame around it. That is
/// also more than an answer with `MAX_PUBLIC_PORTS` ports needs.
pub const MAX_REPLY_BYTES: usize = 2 * MAX_OUTPUT_BYTES + 512;
/// The most text of one `Output`.
pub const MAX_OUTPUT_BYTES: usize = 4 * 1024;
/// The most public ports one answer names (contract K10 Section 6.4.2); more are not reported.
pub const MAX_PUBLIC_PORTS: usize = 32;
/// The reply to [`Command::Adopted`] carries the list (K10 Section 7, "The adopted list").
pub const MAX_ADOPTED_REPLY_BYTES: usize = MAX_ADOPTED_BYTES + 512;

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Message {
    pub origin: String,
    pub device: String,
    pub command: Command,
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Probe,
    ProbeApply,
    ProbeConfigurationV1,
    ProbeFollow,
    /// Whether the program can cancel an apply (contract K10 Section 6.4.6, version 0.13). An
    /// older program refuses it.
    ProbeCancelV1,
    /// The ports that the administrator made public, as the program reports them (K10
    /// Section 6.4.2, "Public ports").
    PublicPorts,
    /// The setting "Graphics processors" (K10 Section 6.4.2, version 0.11), for the claim member
    /// `graphicsProcessors` (Section 4, version 0.12). An older program refuses it.
    GraphicsProcessors,
    /// The list of adopted projects, from the settings at the machine.
    Adopted,
    Item {
        json: String,
    },
    ItemWithConfigurationV1 {
        json: String,
    },
    Follow {
        json: String,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Decision {
    Start,
    /// The start of an apply by a daemon that reads `Starting` and `Cancelled`, and that may
    /// send `Cancel` (K10 Section 6.4.6, version 0.13). Sent only after `CancelV1Available`.
    StartCancellableV1,
    /// The cancel of an apply that started as [`Decision::StartCancellableV1`]. The program
    /// drops it after `Starting`.
    Cancel,
}

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(tag = "outcome", rename_all = "snake_case", deny_unknown_fields)]
pub enum Reply {
    Paired,
    ApplyAvailable,
    ConfigurationV1Available,
    FollowAvailable,
    CancelV1Available,
    PublicPorts {
        ports: Vec<PublicPort>,
    },
    GraphicsProcessors {
        on: bool,
    },
    Adopted {
        list: AdoptedList,
    },
    NeedsFiles,
    Ready,
    Succeeded,
    /// Directly before the command `up` of an apply that started as
    /// [`Decision::StartCancellableV1`]: a cancel after it is refused.
    Starting,
    /// The end of an apply that a cancel ended with no change.
    Cancelled,
    CheckingHealth,
    /// The end of the Docker output of a failed apply, with each value of the environment file
    /// hidden. Lines end with a line end; at most [`MAX_OUTPUT_BYTES`]. A `Failed` follows.
    Output {
        text: String,
    },
    Applied {
        health: Health,
    },
    AppliedWithConfigurationV1 {
        health: Health,
        configuration: Option<configuration::Projection>,
    },
    /// The end of an `application_back` (contract K10 Section 6.4.9): the health after the wait,
    /// and true when the project has a volume, whose data the way back does not bring back.
    WentBack {
        health: Health,
        data_not_restored: bool,
    },
    WentBackWithConfigurationV1 {
        health: Health,
        data_not_restored: bool,
        configuration: Option<configuration::Projection>,
    },
    /// The end of an `application_remove` (contract K10 Section 6.4.8).
    Removed {
        removed: Removed,
    },
    Refused {
        cause: String,
    },
    Failed {
        cause: String,
    },
}

/// Raw output travels only over the dedicated local follow connection.
/// It has no Debug implementation and is never part of a generic Reply.
#[derive(Deserialize, Serialize)]
#[serde(tag = "frame", rename_all = "snake_case", deny_unknown_fields)]
pub enum FollowFrame {
    Line { text: String, cut: bool },
    End { reason: FollowEnd },
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FollowEnd {
    Stopped,
    TargetLost,
    SourceReset,
}

/// One entry of "Public ports" that counts now: an application that the hub installed and a
/// port that its record publishes (K10 Section 6.4.2).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PublicPort {
    pub application: String,
    pub port: u16,
}

/// What a removal took away: a member only for what the item named (contract K10 Section 7).
#[derive(Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Removed {
    pub containers: Count,
    pub networks: Count,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volumes: Option<Count>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub images: Option<Count>,
}

/// The count and the bytes that the engine says it freed; 0 bytes when the engine does not say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Count {
    pub count: u64,
    pub bytes: u64,
}

#[derive(Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Health {
    Healthy,
    Unhealthy,
    NoCheck,
    NotWaited,
}
