#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql enums generate async trait implementations"
)]

use async_graphql::{Enum, ID, InputObject, SimpleObject};
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::fleet::device_leases::{
    Attention, Error, Holder, HolderKind, Kind, ListedLease, Platform, Request, Spec, Stage, View,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Enum)]
pub(super) enum DeviceLeasePlatform {
    Ios,
    Android,
}

impl From<Platform> for DeviceLeasePlatform {
    fn from(platform: Platform) -> Self {
        match platform {
            Platform::Ios => Self::Ios,
            Platform::Android => Self::Android,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Enum)]
pub(super) enum DeviceLeaseKind {
    Simulator,
    Emulator,
    TestPhone,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Enum)]
pub(super) enum DeviceLeaseStage {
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

#[derive(Clone, Copy, Debug, Eq, PartialEq, Enum)]
enum DeviceLeaseAttentionKind {
    WaitingForConfirmation,
    NeedsAttention,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Enum)]
enum DeviceLeaseAttentionReason {
    PhoneCleanupConfirmation,
    ReclaimFailed,
    NoWorker,
    PreparationFailed,
}

#[derive(SimpleObject)]
struct DeviceLeaseAttention {
    kind: DeviceLeaseAttentionKind,
    reason: DeviceLeaseAttentionReason,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Enum)]
enum DeviceLeaseHolderKind {
    Login,
    Browser,
    ApiKey,
}

#[derive(SimpleObject)]
struct DeviceLeaseHolder {
    id: ID,
    kind: DeviceLeaseHolderKind,
    display_name: Option<String>,
}

#[derive(SimpleObject)]
pub(super) struct DeviceLease {
    id: ID,
    generation: i32,
    platform: DeviceLeasePlatform,
    kind: DeviceLeaseKind,
    stage: DeviceLeaseStage,
    node_id: Option<ID>,
    display_name: Option<String>,
    estimate_seconds: Option<i32>,
    ends_at: Option<DateTime<Utc>>,
    attention: Option<DeviceLeaseAttention>,
    holder: Option<DeviceLeaseHolder>,
    /// Whether this connection holds the lease, when listing leases.
    held_by_caller: Option<bool>,
}

impl From<View> for DeviceLease {
    fn from(view: View) -> Self {
        Self {
            id: ID(view.scope.lease.to_string()),
            generation: view.scope.generation,
            platform: view.platform.into(),
            kind: match view.kind {
                Kind::Simulator => DeviceLeaseKind::Simulator,
                Kind::Emulator => DeviceLeaseKind::Emulator,
                Kind::TestPhone => DeviceLeaseKind::TestPhone,
            },
            stage: view.stage.into(),
            node_id: view.node.map(|node| ID(node.to_string())),
            display_name: None,
            estimate_seconds: view
                .estimate_seconds
                .and_then(|time| i32::try_from(time).ok()),
            ends_at: view.ends_at,
            attention: view.attention.map(DeviceLeaseAttention::from),
            holder: None,
            held_by_caller: None,
        }
    }
}

impl From<ListedLease> for DeviceLease {
    fn from(item: ListedLease) -> Self {
        let mut lease = Self::from(item.view);
        lease.holder = item.holder.map(DeviceLeaseHolder::from);
        lease.held_by_caller = Some(item.held_by_caller);
        lease
    }
}

impl From<Stage> for DeviceLeaseStage {
    fn from(stage: Stage) -> Self {
        match stage {
            Stage::Requested => Self::Requested,
            Stage::Queued => Self::Queued,
            Stage::Downloading => Self::Downloading,
            Stage::Reclaiming => Self::Reclaiming,
            Stage::Provisioning => Self::Provisioning,
            Stage::Booting => Self::Booting,
            Stage::Ready => Self::Ready,
            Stage::Releasing => Self::Releasing,
            Stage::Ended => Self::Ended,
        }
    }
}

impl From<Attention> for DeviceLeaseAttention {
    fn from(attention: Attention) -> Self {
        let kind = match attention {
            Attention::WaitingForConfirmation => DeviceLeaseAttentionKind::WaitingForConfirmation,
            _ => DeviceLeaseAttentionKind::NeedsAttention,
        };
        let reason = match attention {
            Attention::WaitingForConfirmation => {
                DeviceLeaseAttentionReason::PhoneCleanupConfirmation
            }
            Attention::ReclaimFailed => DeviceLeaseAttentionReason::ReclaimFailed,
            Attention::NoWorker => DeviceLeaseAttentionReason::NoWorker,
            Attention::PreparationFailed => DeviceLeaseAttentionReason::PreparationFailed,
        };
        Self { kind, reason }
    }
}

impl From<Holder> for DeviceLeaseHolder {
    fn from(holder: Holder) -> Self {
        Self {
            id: ID(holder.token.to_string()),
            kind: match holder.kind {
                HolderKind::Login => DeviceLeaseHolderKind::Login,
                HolderKind::Browser => DeviceLeaseHolderKind::Browser,
                HolderKind::ApiKey => DeviceLeaseHolderKind::ApiKey,
            },
            display_name: holder.name,
        }
    }
}

#[derive(InputObject)]
pub(super) struct RequestDeviceLeaseInput {
    request_id: ID,
    platform: DeviceLeasePlatform,
    kind: DeviceLeaseKind,
    runtime_id: Option<String>,
    device_type_id: Option<String>,
    test_phone_id: Option<ID>,
}

impl TryFrom<RequestDeviceLeaseInput> for Request {
    type Error = Error;

    fn try_from(input: RequestDeviceLeaseInput) -> Result<Self, Error> {
        let request_id = input.request_id.parse().map_err(|_| Error::Validation)?;
        let platform = match input.platform {
            DeviceLeasePlatform::Ios => Platform::Ios,
            DeviceLeasePlatform::Android => Platform::Android,
        };
        let (kind, spec) = match (
            platform,
            input.kind,
            input.runtime_id,
            input.device_type_id,
            input.test_phone_id,
        ) {
            (Platform::Ios, DeviceLeaseKind::Simulator, Some(runtime), Some(device_type), None) => {
                (
                    Kind::Simulator,
                    Spec::IosSimulator {
                        runtime,
                        device_type,
                    },
                )
            }
            (
                Platform::Android,
                DeviceLeaseKind::Emulator,
                Some(image),
                Some(device_type),
                None,
            ) => (Kind::Emulator, Spec::AndroidEmulator { image, device_type }),
            (_, DeviceLeaseKind::TestPhone, None, None, Some(phone)) => {
                let reference = phone.parse::<Uuid>().map_err(|_| Error::Validation)?;
                (Kind::TestPhone, Spec::TestPhone { reference })
            }
            _ => return Err(Error::Validation),
        };
        Ok(Self {
            request_id,
            platform,
            kind,
            spec,
        })
    }
}
