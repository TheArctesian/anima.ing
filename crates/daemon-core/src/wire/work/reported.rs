//! The answer of the hub to a report: the lease, a stop and the end of the log (K10 Section 7).
use serde::{Deserialize, Serialize};

use super::Lease;

/// Why the hub tells a machine to stop a job (K10 Section 7).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    Operator,
    RunnersOff,
    Update,
    Superseded,
    Expired,
    /// The cancel of an `application_apply` (K10 Section 6.4.6, version 0.13): only for a holder
    /// that was offered the item with `applicationApplyCancelV1`.
    Cancel,
}

impl StopReason {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Operator => "operator",
            Self::RunnersOff => "runners_off",
            Self::Update => "update",
            Self::Superseded => "superseded",
            Self::Expired => "expired",
            Self::Cancel => "cancel",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StopOrder {
    pub reason: StopReason,
}

/// The answer to a report; `log_end` is the end of the log that the hub holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reported {
    pub lease: Lease,
    pub stop: Option<StopOrder>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log_end: Option<u64>,
}
