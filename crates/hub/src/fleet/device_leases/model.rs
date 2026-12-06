use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::PhoneCleanupReceipt;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Claim, Holder};
use crate::ids::DeviceId;

pub(super) const RENEW_TTL: TimeDelta = TimeDelta::minutes(15);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    Ios,
    Android,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Simulator,
    Emulator,
    TestPhone,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Spec {
    IosSimulator {
        runtime: String,
        device_type: String,
    },
    AndroidEmulator {
        image: String,
        device_type: String,
    },
    TestPhone {
        reference: Uuid,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Request {
    pub request_id: Uuid,
    pub platform: Platform,
    pub kind: Kind,
    pub spec: Spec,
}

impl Request {
    pub(super) fn valid(&self) -> bool {
        match (&self.spec, self.platform, self.kind) {
            (
                Spec::IosSimulator {
                    runtime,
                    device_type,
                },
                Platform::Ios,
                Kind::Simulator,
            ) => inventory_id(runtime) && inventory_id(device_type),
            (Spec::AndroidEmulator { image, device_type }, Platform::Android, Kind::Emulator) => {
                inventory_id(image) && inventory_id(device_type)
            }
            (Spec::TestPhone { reference }, _, Kind::TestPhone) => !reference.is_nil(),
            _ => false,
        }
    }

    #[must_use]
    pub const fn phone(&self) -> Option<Uuid> {
        match self.spec {
            Spec::TestPhone { reference } => Some(reference),
            _ => None,
        }
    }
}

fn inventory_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 512
        && value.trim() == value
        && !value.chars().any(char::is_control)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct LeaseScope {
    pub lease: Uuid,
    pub generation: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Requested,
    Queued,
    Downloading,
    Reclaiming,
    Provisioning,
    Booting,
    Ready,
    Releasing,
    Ended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Attention {
    WaitingForConfirmation,
    ReclaimFailed,
    NoWorker,
    PreparationFailed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EndReason {
    Released,
    Lapsed,
    MaximumAge,
    NoWorker,
    PreparationFailed,
    TokenRevoked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct End {
    pub at: DateTime<Utc>,
    pub reason: EndReason,
    pub renewals: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Policy {
    maximum_age: TimeDelta,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            maximum_age: TimeDelta::hours(4),
        }
    }
}

impl Policy {
    /// # Errors
    /// Returns `Validation` for a nonpositive maximum age.
    pub fn new(maximum_age: TimeDelta) -> Result<Self, Error> {
        if maximum_age <= TimeDelta::zero() {
            return Err(Error::Validation);
        }
        Ok(Self { maximum_age })
    }

    #[must_use]
    pub fn maximum_age(self) -> TimeDelta {
        self.maximum_age
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, thiserror::Error)]
pub enum Error {
    #[error("this token cannot hold a device lease")]
    Forbidden,
    #[error("the device lease was not found")]
    NotFound,
    #[error("the device lease request is incompatible")]
    Validation,
    #[error("the device lease state or request conflicts")]
    Conflict,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lease {
    pub(super) scope: LeaseScope,
    pub(super) holder: Holder,
    pub(super) request: Request,
    pub(super) requested_at: DateTime<Utc>,
    pub(super) granted_at: Option<DateTime<Utc>>,
    pub(super) renewed_at: Option<DateTime<Utc>>,
    pub(super) renewals: u32,
    pub(super) stage: Stage,
    pub(super) estimate_seconds: Option<u32>,
    pub(super) attention: Option<Attention>,
    pub(super) prepare: Option<Claim>,
    pub(super) reclaim: Option<Claim>,
    pub(super) end: Option<End>,
    pub(super) release_receipt: Option<View>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) phone_cleanup: Option<PhoneCleanupReceipt>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct View {
    pub scope: LeaseScope,
    pub platform: Platform,
    pub kind: Kind,
    pub stage: Stage,
    pub node: Option<DeviceId>,
    pub estimate_seconds: Option<u32>,
    pub ends_at: Option<DateTime<Utc>>,
    pub attention: Option<Attention>,
    pub end: Option<End>,
}

/// A list entry with holder details available only to the account operator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedLease {
    pub view: View,
    pub holder: Option<Holder>,
    pub held_by_caller: bool,
}

impl Lease {
    #[must_use]
    pub fn view(&self, policy: Policy) -> View {
        View {
            scope: self.scope,
            platform: self.request.platform,
            kind: self.request.kind,
            stage: self.stage,
            node: self.prepare.map(|claim| claim.worker.node),
            estimate_seconds: self.estimate_seconds,
            ends_at: self
                .end
                .map(|end| end.at)
                .or_else(|| self.deadline(policy).map(|(time, _)| time)),
            attention: self.attention,
            end: self.end,
        }
    }

    pub(super) fn deadline(&self, policy: Policy) -> Option<(DateTime<Utc>, EndReason)> {
        let end = |at: DateTime<Utc>, after| {
            at.checked_add_signed(after)
                .unwrap_or(DateTime::<Utc>::MAX_UTC)
        };
        let hard = end(self.granted_at?, policy.maximum_age());
        let lapse = end(self.renewed_at?, RENEW_TTL);
        Some(if hard <= lapse {
            (hard, EndReason::MaximumAge)
        } else {
            (lapse, EndReason::Lapsed)
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AuditKind {
    Requested,
    Granted,
    Ended(End),
    Reclaimed { clean: bool },
    PhoneCleanupConfirmed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Audit {
    pub scope: LeaseScope,
    pub holder: Holder,
    pub actor: Option<Holder>,
    pub at: DateTime<Utc>,
    pub kind: AuditKind,
}
