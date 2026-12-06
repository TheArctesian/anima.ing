use daemon_core::wire::{DeviceKind, DevicePlatform, DevicePrepare, DeviceReclaim};
use uuid::Uuid;

use super::*;
use crate::device_leases::android::tests::{Fixture, IMAGE, PROFILE};

#[tokio::test]
async fn th137_k10_routes_android_and_reclaims_only_the_recorded_generation() {
    let sdk = Fixture::new();
    let mut adapters = Adapters {
        android: Some(sdk.open()),
        cleanup_pending: false,
        #[cfg(target_os = "macos")]
        ios: None,
    };
    assert!(adapters.can_prepare().await);
    let lease = Uuid::from_u128(17);
    let generation = 3.try_into().unwrap();
    let (stage, observed) = watch::channel(DeviceStage::Provisioning);
    let prepare = DeviceParameters::Prepare(DevicePrepare {
        lease,
        generation,
        platform: DevicePlatform::Android,
        kind: DeviceKind::Emulator,
        spec: DeviceSpec::AndroidEmulator {
            image: IMAGE.into(),
            device_type: PROFILE.into(),
        },
    });
    adapters.execute(prepare, stage.clone()).await.unwrap();
    assert_eq!(*observed.borrow(), DeviceStage::Booting);
    let wrong = DeviceParameters::Reclaim(DeviceReclaim {
        lease,
        generation: 2.try_into().unwrap(),
    });
    assert_eq!(
        adapters.execute(wrong, stage.clone()).await,
        Err(DeviceFailure::DeviceLost)
    );
    let foreign = DeviceParameters::Reclaim(DeviceReclaim {
        lease: Uuid::from_u128(18),
        generation,
    });
    assert_eq!(
        adapters.execute(foreign, stage.clone()).await,
        Err(DeviceFailure::Unconfirmed)
    );
    let reclaim = DeviceParameters::Reclaim(DeviceReclaim { lease, generation });
    adapters
        .execute(reclaim.clone(), stage.clone())
        .await
        .unwrap();
    assert_eq!(*observed.borrow(), DeviceStage::Reclaiming);
    adapters.execute(reclaim, stage).await.unwrap();
}
