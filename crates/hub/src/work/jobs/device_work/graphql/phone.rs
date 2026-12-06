#![expect(
    clippy::unused_async_trait_impl,
    reason = "async-graphql generates the async output implementation"
)]

use async_graphql::{Enum, ID, SimpleObject};
use daemon_core::wire::{PhoneCleanupReceipt, PhoneRemoval};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Enum)]
enum DevicePhoneRemovalKind {
    App,
    File,
}

#[derive(SimpleObject)]
struct DevicePhoneRemoval {
    kind: DevicePhoneRemovalKind,
    label: String,
}

#[derive(SimpleObject)]
pub(super) struct DevicePhoneCleanupReceipt {
    id: ID,
    removed: Vec<DevicePhoneRemoval>,
}

impl From<&PhoneCleanupReceipt> for DevicePhoneCleanupReceipt {
    fn from(receipt: &PhoneCleanupReceipt) -> Self {
        Self {
            id: ID(receipt.id.to_string()),
            removed: receipt
                .removed
                .iter()
                .map(|removal| match removal {
                    PhoneRemoval::App { identifier } => DevicePhoneRemoval {
                        kind: DevicePhoneRemovalKind::App,
                        label: identifier.clone(),
                    },
                    PhoneRemoval::File { relative_name } => DevicePhoneRemoval {
                        kind: DevicePhoneRemovalKind::File,
                        label: relative_name.clone(),
                    },
                })
                .collect(),
        }
    }
}
