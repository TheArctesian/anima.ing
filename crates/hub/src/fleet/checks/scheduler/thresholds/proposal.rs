//! The exact, typed proposal Checks stores before authorization.
#![expect(
    clippy::unused_async_trait_impl,
    reason = "async-graphql Enum derive generates async trait implementations"
)]

use async_graphql::Enum;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::ids::DeviceId;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Enum, Serialize, Deserialize)]
pub(crate) enum DeviceThresholdMetric {
    Cpu,
    Memory,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ExactRule {
    pub(crate) id: Uuid,
    pub(crate) revision: Uuid,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Criteria {
    pub(crate) threshold_basis_points: i32,
    pub(crate) destination_ids: Vec<Uuid>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Change {
    Create {
        metric: DeviceThresholdMetric,
        criteria: Criteria,
    },
    Update {
        rule: ExactRule,
        criteria: Criteria,
    },
    Mute {
        rule: ExactRule,
        until: DateTime<Utc>,
    },
    ClearMute(ExactRule),
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Proposal {
    pub(crate) device: DeviceId,
    pub(crate) caller_request_id: Uuid,
    pub(crate) change: Change,
}
