//! Screen publishing uses the same privately owned simulator as the work attempt.

mod encode;
mod socket;

use std::{collections::HashMap, num::NonZeroU32, sync::Arc};

use daemon_core::wire::DeviceScope;
use tokio::{sync::Mutex, task::JoinHandle, time::Instant};

use super::{HubTarget, platforms::Adapters};
#[cfg(target_os = "macos")]
use crate::device_leases::ios::{LeaseGeneration, SimulatorScreenshot};
use crate::device_leases::{LeaseKey, android::AndroidAvccBatch};

const MAX_READY_SCREENS: usize = 8;

#[derive(Default)]
pub(super) struct Screens {
    publishers: HashMap<ScreenLease, JoinHandle<()>>,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum ScreenLease {
    #[cfg(target_os = "macos")]
    Simulator(LeaseGeneration),
    Emulator(LeaseKey),
}

impl ScreenLease {
    fn scope(self) -> LeaseKey {
        match self {
            #[cfg(target_os = "macos")]
            Self::Simulator(lease) => {
                let (lease, generation) = lease.ids();
                LeaseKey { lease, generation }
            }
            Self::Emulator(key) => key,
        }
    }

    async fn capture(self, store: &Mutex<Adapters>, permit: Instant) -> Option<Snapshot> {
        let mut adapters = store.lock().await;
        match self {
            #[cfg(target_os = "macos")]
            Self::Simulator(lease) => adapters
                .capture_simulator(lease, permit)
                .await
                .ok()
                .map(Snapshot::Simulator),
            Self::Emulator(lease) => adapters
                .capture_emulator(lease, permit)
                .await
                .map(Snapshot::Emulator),
        }
    }
}

enum Snapshot {
    #[cfg(target_os = "macos")]
    Simulator(SimulatorScreenshot),
    Emulator(AndroidAvccBatch),
}

fn ready_screens(adapters: &Adapters) -> impl Iterator<Item = ScreenLease> + '_ {
    let android = adapters.visible_emulators().map(ScreenLease::Emulator);
    #[cfg(target_os = "macos")]
    return adapters
        .visible_simulators()
        .map(ScreenLease::Simulator)
        .chain(android);
    #[cfg(not(target_os = "macos"))]
    android
}

impl Screens {
    pub(super) fn refresh(&mut self, target: &HubTarget, store: &Arc<Mutex<Adapters>>) {
        let Ok(owned) = store.try_lock() else {
            return;
        };
        let ready: Vec<_> = ready_screens(&owned).take(MAX_READY_SCREENS).collect();
        drop(owned);
        self.publishers.retain(|scope, publisher| {
            let live = ready.contains(scope) && !publisher.is_finished();
            if !live {
                publisher.abort();
            }
            live
        });
        for lease in ready {
            self.publishers.entry(lease).or_insert_with(|| {
                tokio::spawn(socket::watch(target.clone(), store.clone(), lease))
            });
        }
    }

    pub(super) fn reclaim(&mut self, scope: DeviceScope) {
        let Some(generation) = u32::try_from(scope.generation.get())
            .ok()
            .and_then(NonZeroU32::new)
        else {
            return;
        };
        let scope = LeaseKey {
            lease: scope.lease,
            generation,
        };
        self.publishers.retain(|lease, publisher| {
            if lease.scope() == scope {
                publisher.abort();
                false
            } else {
                true
            }
        });
    }
}

impl Drop for Screens {
    fn drop(&mut self) {
        for publisher in self.publishers.values() {
            publisher.abort();
        }
    }
}
