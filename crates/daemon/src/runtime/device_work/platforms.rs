//! Select installed, registered simulator adapters without trusting a work item to name a target.

#[cfg(test)]
mod tests;

use std::{num::NonZeroU32, path::PathBuf};

use daemon_core::wire::{DeviceFailure, DeviceParameters, DeviceScope, DeviceSpec, DeviceStage};
use tokio::sync::watch;

#[cfg(target_os = "macos")]
use crate::device_leases::ios::{
    LeaseGeneration, SimulatorError, SimulatorLeases, SimulatorScreenshot, SimulatorSpec,
    SimulatorStage,
};
use crate::{
    config::home::Home,
    device_leases::{
        LeaseKey,
        android::{EmulatorError, EmulatorLeases, EmulatorSpec, EmulatorStage},
    },
};

pub(super) struct Adapters {
    android: Option<EmulatorLeases>,
    cleanup_pending: bool,
    #[cfg(target_os = "macos")]
    ios: Option<SimulatorLeases>,
}

impl Adapters {
    #[cfg(target_os = "macos")]
    pub(super) fn visible_simulators(&self) -> impl Iterator<Item = LeaseGeneration> + '_ {
        self.ios.iter().flat_map(SimulatorLeases::screen_ready)
    }

    pub(super) fn visible_emulators(&self) -> impl Iterator<Item = LeaseKey> + '_ {
        self.android.iter().flat_map(EmulatorLeases::screen_ready)
    }

    pub(super) async fn capture_emulator(
        &mut self,
        lease: LeaseKey,
        permit: tokio::time::Instant,
    ) -> Option<crate::device_leases::android::AndroidAvccBatch> {
        self.android
            .as_mut()?
            .capture_avcc(lease, permit)
            .await
            .ok()
    }

    #[cfg(target_os = "macos")]
    pub(super) async fn capture_simulator(
        &mut self,
        lease: LeaseGeneration,
        permit: tokio::time::Instant,
    ) -> Result<SimulatorScreenshot, SimulatorError> {
        self.ios
            .as_mut()
            .ok_or(SimulatorError::Ended)?
            .capture_screenshot(lease, permit)
            .await
    }

    pub(super) async fn open(home: &Home) -> Option<Self> {
        let android = open_android(home);
        #[cfg(target_os = "macos")]
        let ios = SimulatorLeases::open(home).ok();
        #[cfg(target_os = "macos")]
        if android.is_none() && ios.is_none() {
            return None;
        }
        #[cfg(not(target_os = "macos"))]
        android.as_ref()?;
        let mut adapters = Self {
            android,
            cleanup_pending: false,
            #[cfg(target_os = "macos")]
            ios,
        };
        adapters.resume_cleanup().await;
        Some(adapters)
    }

    pub(super) async fn resume_cleanup(&mut self) {
        let android = if let Some(adapter) = &mut self.android {
            adapter
                .resume_reclaims()
                .await
                .iter()
                .any(|(_, result)| result.is_err())
        } else {
            false
        };
        #[cfg(target_os = "macos")]
        let apple = if let Some(adapter) = &mut self.ios {
            adapter
                .resume_reclaims()
                .await
                .iter()
                .any(|(_, result)| result.is_err())
        } else {
            false
        };
        #[cfg(not(target_os = "macos"))]
        let apple = false;
        let unresolved = android || apple;
        if unresolved && !self.cleanup_pending {
            tracing::warn!("Previously authorized device cleanup remains unconfirmed.");
        }
        self.cleanup_pending = unresolved;
    }

    pub(super) const fn blocked_prepares(&self) -> bool {
        self.cleanup_pending
    }

    pub(super) async fn android_offers(&self) -> Option<daemon_core::wire::AndroidEmulatorOffers> {
        if self.cleanup_pending || !cfg!(target_os = "linux") {
            return None;
        }
        self.android.as_ref()?.offers().await.ok()
    }

    pub(super) async fn can_prepare(&self) -> bool {
        if self.cleanup_pending {
            return false;
        }
        if self
            .android
            .as_ref()
            .is_some_and(EmulatorLeases::can_prepare)
        {
            return true;
        }
        #[cfg(target_os = "macos")]
        if let Some(ios) = &self.ios {
            return ios_can_prepare(ios).await;
        }
        std::future::ready(false).await
    }

    pub(super) async fn execute(
        &mut self,
        parameters: DeviceParameters,
        stages: watch::Sender<DeviceStage>,
    ) -> Result<(), DeviceFailure> {
        let lease = lease_key(parameters.scope())?;
        match parameters {
            DeviceParameters::Prepare(wanted) => match wanted.spec {
                DeviceSpec::AndroidEmulator { image, device_type } => {
                    let spec = EmulatorSpec::new(image, device_type).map_err(android_failure)?;
                    let android = self.android.as_mut().ok_or(DeviceFailure::Unavailable)?;
                    android
                        .prepare(lease, spec, |stage| {
                            stages.send_replace(android_stage(stage));
                        })
                        .await
                        .map_err(android_failure)
                }
                #[cfg(target_os = "macos")]
                DeviceSpec::IosSimulator {
                    runtime,
                    device_type,
                } => {
                    let spec = SimulatorSpec::new(runtime, device_type).map_err(ios_failure)?;
                    let ios = self.ios.as_mut().ok_or(DeviceFailure::Unavailable)?;
                    ios.prepare(ios_key(lease)?, spec, |stage| {
                        stages.send_replace(ios_stage(stage));
                    })
                    .await
                    .map(|_| ())
                    .map_err(ios_failure)
                }
                _ => Err(DeviceFailure::UnsupportedSpec),
            },
            DeviceParameters::Reclaim(_) => self.reclaim(lease, stages).await,
        }
    }

    async fn reclaim(
        &mut self,
        lease: LeaseKey,
        stages: watch::Sender<DeviceStage>,
    ) -> Result<(), DeviceFailure> {
        let android = self
            .android
            .as_ref()
            .map_or(Ok(false), |adapter| adapter.owns(lease))
            .map_err(android_failure)?;
        #[cfg(target_os = "macos")]
        let apple = self.ios.as_ref().map_or(Ok(false), |adapter| {
            adapter.owns(ios_key(lease)?).map_err(ios_failure)
        })?;
        #[cfg(target_os = "macos")]
        if apple {
            if android {
                return Err(DeviceFailure::Unconfirmed);
            }
            let ios = self.ios.as_mut().ok_or(DeviceFailure::Unavailable)?;
            let result = ios
                .reclaim(ios_key(lease)?, |stage| {
                    stages.send_replace(ios_stage(stage));
                })
                .await
                .map_err(ios_failure)
                .map_err(cleanup_failure);
            self.cleanup_pending |= result.is_err();
            return result;
        }
        if !android {
            return Err(DeviceFailure::Unconfirmed);
        }
        let android = self.android.as_mut().ok_or(DeviceFailure::Unavailable)?;
        let result = android
            .reclaim(lease, |stage| {
                stages.send_replace(android_stage(stage));
            })
            .await
            .map_err(android_failure)
            .map_err(cleanup_failure);
        self.cleanup_pending |= result.is_err();
        result
    }
}

fn open_android(home: &Home) -> Option<EmulatorLeases> {
    let sdk = std::env::var_os("ANDROID_SDK_ROOT").or_else(|| std::env::var_os("ANDROID_HOME"))?;
    let java = std::env::var_os("JAVA_HOME")?;
    EmulatorLeases::open(home, &PathBuf::from(sdk), &PathBuf::from(java)).ok()
}

fn lease_key(scope: DeviceScope) -> Result<LeaseKey, DeviceFailure> {
    let generation = u32::try_from(i32::from(scope.generation))
        .ok()
        .and_then(NonZeroU32::new)
        .ok_or(DeviceFailure::UnsupportedSpec)?;
    Ok(LeaseKey {
        lease: scope.lease,
        generation,
    })
}

const fn cleanup_failure(failure: DeviceFailure) -> DeviceFailure {
    match failure {
        DeviceFailure::Unconfirmed => failure,
        _ => DeviceFailure::CleanupFailed,
    }
}

const fn android_stage(stage: EmulatorStage) -> DeviceStage {
    match stage {
        EmulatorStage::Provisioning => DeviceStage::Provisioning,
        EmulatorStage::Booting => DeviceStage::Booting,
        EmulatorStage::Reclaiming => DeviceStage::Reclaiming,
    }
}

const fn android_failure(error: EmulatorError) -> DeviceFailure {
    match error {
        EmulatorError::BootFailed => DeviceFailure::BootFailed,
        EmulatorError::Selection => DeviceFailure::UnsupportedSpec,
        EmulatorError::Busy | EmulatorError::Tool => DeviceFailure::Unavailable,
        EmulatorError::Ownership | EmulatorError::Unconfirmed => DeviceFailure::Unconfirmed,
        EmulatorError::Lease | EmulatorError::Conflict | EmulatorError::Ended => {
            DeviceFailure::DeviceLost
        }
        EmulatorError::Storage => DeviceFailure::PrepareFailed,
    }
}

#[cfg(target_os = "macos")]
async fn ios_can_prepare(store: &SimulatorLeases) -> bool {
    use daemon_core::inventory::mobile::Probe;
    let found = store.inventory().await;
    matches!(found.simulator_runtimes, Probe::Read(runtimes) if runtimes.entries.iter().any(|entry| entry.available))
        && matches!(found.device_types, Probe::Read(types) if !types.entries.is_empty())
}

#[cfg(target_os = "macos")]
fn ios_key(key: LeaseKey) -> Result<LeaseGeneration, DeviceFailure> {
    LeaseGeneration::new(key.lease, key.generation).map_err(|_| DeviceFailure::UnsupportedSpec)
}

#[cfg(target_os = "macos")]
const fn ios_stage(stage: SimulatorStage) -> DeviceStage {
    match stage {
        SimulatorStage::Provisioning => DeviceStage::Provisioning,
        SimulatorStage::Booting => DeviceStage::Booting,
        SimulatorStage::Reclaiming => DeviceStage::Reclaiming,
    }
}

#[cfg(target_os = "macos")]
const fn ios_failure(error: SimulatorError) -> DeviceFailure {
    match error {
        SimulatorError::BootFailed => DeviceFailure::BootFailed,
        SimulatorError::Selection => DeviceFailure::UnsupportedSpec,
        SimulatorError::Busy | SimulatorError::Tool => DeviceFailure::Unavailable,
        SimulatorError::Ownership | SimulatorError::Unconfirmed | SimulatorError::TimedOut => {
            DeviceFailure::Unconfirmed
        }
        SimulatorError::Lease | SimulatorError::Conflict | SimulatorError::Ended => {
            DeviceFailure::DeviceLost
        }
        SimulatorError::Storage | SimulatorError::InvalidResponse => DeviceFailure::PrepareFailed,
    }
}
