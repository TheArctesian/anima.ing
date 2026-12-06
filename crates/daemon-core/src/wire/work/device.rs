//! The fixed request and reporting fields of a K10 device lease.

mod phone;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::{Reported, WorkState, WorkType};
use crate::inventory::mobile::{offered_identifier, offered_package};
pub use phone::{PhoneCleanupReceipt, PhoneRemoval};

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "i32", into = "i32")]
pub struct DeviceGeneration(i32);

impl DeviceGeneration {
    #[must_use]
    pub const fn get(self) -> i32 {
        self.0
    }
}

impl TryFrom<i32> for DeviceGeneration {
    type Error = InvalidDeviceWork;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        if value > 0 {
            Ok(Self(value))
        } else {
            Err(InvalidDeviceWork)
        }
    }
}

impl From<DeviceGeneration> for i32 {
    fn from(value: DeviceGeneration) -> Self {
        value.0
    }
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct DeviceScope {
    pub lease: Uuid,
    pub generation: DeviceGeneration,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DevicePlatform {
    Ios,
    Android,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceKind {
    Simulator,
    Emulator,
    TestPhone,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DeviceSpec {
    IosSimulator {
        runtime: String,
        device_type: String,
    },
    AndroidEmulator {
        image: String,
        device_type: String,
    },
    TestPhone {
        device: Uuid,
    },
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DevicePrepare {
    pub lease: Uuid,
    pub generation: DeviceGeneration,
    pub platform: DevicePlatform,
    pub kind: DeviceKind,
    pub spec: DeviceSpec,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeviceReclaim {
    pub lease: Uuid,
    pub generation: DeviceGeneration,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DeviceParameters {
    Prepare(DevicePrepare),
    Reclaim(DeviceReclaim),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("invalid device lease work")]
pub struct InvalidDeviceWork;

impl DeviceParameters {
    /// Reads only the fixed parameters allowed for the selected device work type.
    /// # Errors
    /// The type, lease fence, platform, device kind or inventory selector is invalid.
    pub fn decode(work_type: WorkType, value: &Value) -> Result<Self, InvalidDeviceWork> {
        let parameters = match work_type {
            WorkType::DevicePrepare => {
                let wanted = DevicePrepare::deserialize(value).map_err(|_| InvalidDeviceWork)?;
                if !wanted.spec.matches(wanted.platform, wanted.kind) {
                    return Err(InvalidDeviceWork);
                }
                Self::Prepare(wanted)
            }
            WorkType::DeviceReclaim => {
                Self::Reclaim(DeviceReclaim::deserialize(value).map_err(|_| InvalidDeviceWork)?)
            }
            _ => return Err(InvalidDeviceWork),
        };
        if parameters.scope().lease.is_nil() {
            return Err(InvalidDeviceWork);
        }
        Ok(parameters)
    }

    #[must_use]
    pub const fn scope(&self) -> DeviceScope {
        let (lease, generation) = match self {
            Self::Prepare(item) => (item.lease, item.generation),
            Self::Reclaim(item) => (item.lease, item.generation),
        };
        DeviceScope { lease, generation }
    }
}

impl DeviceSpec {
    fn matches(&self, platform: DevicePlatform, kind: DeviceKind) -> bool {
        match (platform, kind, self) {
            (
                DevicePlatform::Ios,
                DeviceKind::Simulator,
                Self::IosSimulator {
                    runtime,
                    device_type,
                },
            ) => {
                runtime.starts_with("com.apple.CoreSimulator.SimRuntime.iOS-")
                    && device_type.starts_with("com.apple.CoreSimulator.SimDeviceType.")
                    && offered_identifier(runtime)
                    && offered_identifier(device_type)
            }
            (
                DevicePlatform::Android,
                DeviceKind::Emulator,
                Self::AndroidEmulator { image, device_type },
            ) => {
                image.starts_with("system-images;")
                    && offered_package(image)
                    && offered_identifier(device_type)
                    && device_type
                        .as_bytes()
                        .first()
                        .is_some_and(u8::is_ascii_alphanumeric)
            }
            (_, DeviceKind::TestPhone, Self::TestPhone { device }) => !device.is_nil(),
            _ => false,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceStage {
    Downloading,
    Provisioning,
    Booting,
    Reclaiming,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceFailure {
    Unavailable,
    UnsupportedSpec,
    PrepareFailed,
    BootFailed,
    CleanupFailed,
    DeviceLost,
    Unconfirmed,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum DeviceReport {
    Progress {
        lease: Uuid,
        generation: DeviceGeneration,
        stage: DeviceStage,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        estimate_seconds: Option<u32>,
    },
    Ready {
        lease: Uuid,
        generation: DeviceGeneration,
    },
    Clean {
        lease: Uuid,
        generation: DeviceGeneration,
    },
    PhoneClean {
        lease: Uuid,
        generation: DeviceGeneration,
        receipt: PhoneCleanupReceipt,
    },
    Failed {
        lease: Uuid,
        generation: DeviceGeneration,
        reason: DeviceFailure,
    },
}

impl DeviceReport {
    #[must_use]
    pub const fn scope(&self) -> DeviceScope {
        let (lease, generation) = match *self {
            Self::Progress {
                lease, generation, ..
            }
            | Self::Ready { lease, generation }
            | Self::Clean { lease, generation }
            | Self::PhoneClean {
                lease, generation, ..
            }
            | Self::Failed {
                lease, generation, ..
            } => (lease, generation),
        };
        DeviceScope { lease, generation }
    }

    #[must_use]
    pub fn fits(&self, work_type: WorkType, state: WorkState) -> bool {
        match *self {
            Self::Progress {
                stage,
                estimate_seconds,
                ..
            } => {
                matches!(state, WorkState::Preparing | WorkState::Running)
                    && estimate_seconds.is_none_or(|seconds| i32::try_from(seconds).is_ok())
                    && match stage {
                        DeviceStage::Reclaiming => work_type == WorkType::DeviceReclaim,
                        _ => work_type == WorkType::DevicePrepare,
                    }
            }
            Self::Ready { .. } => work_type == WorkType::DevicePrepare && state == WorkState::Done,
            Self::Clean { .. } => work_type == WorkType::DeviceReclaim && state == WorkState::Done,
            Self::PhoneClean { ref receipt, .. } => {
                work_type == WorkType::DeviceReclaim && state == WorkState::Done && receipt.valid()
            }
            Self::Failed { .. } => {
                work_type.is_device()
                    && matches!(
                        state,
                        WorkState::Failed | WorkState::Stopped | WorkState::Refused
                    )
            }
        }
    }
}

/// K10 device acknowledgement. Progress can authorize work for a bounded interval
/// measured from the node's local monotonic request start. Final receipts have no permit.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceReported {
    #[serde(flatten)]
    pub receipt: Reported,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permit_ms: Option<u32>,
}
