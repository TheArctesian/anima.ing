//! Screen publishing uses the same privately owned simulator as the work attempt.

mod encode;
mod socket;

use std::{collections::HashMap, num::NonZeroU32, sync::Arc};

use daemon_core::wire::DeviceScope;
use tokio::{sync::Mutex, task::JoinHandle};

use super::{HubTarget, platforms::Adapters};
use crate::device_leases::ios::LeaseGeneration;

const MAX_READY_SCREENS: usize = 8;

#[derive(Default)]
pub(super) struct Screens {
    publishers: HashMap<LeaseGeneration, JoinHandle<()>>,
}

impl Screens {
    pub(super) fn refresh(&mut self, target: &HubTarget, store: &Arc<Mutex<Adapters>>) {
        let Ok(owned) = store.try_lock() else {
            return;
        };
        let ready: Vec<_> = owned.visible_simulators().take(MAX_READY_SCREENS).collect();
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
        if let Ok(lease) = LeaseGeneration::new(scope.lease, generation)
            && let Some(publisher) = self.publishers.remove(&lease)
        {
            publisher.abort();
        }
    }
}

impl Drop for Screens {
    fn drop(&mut self) {
        for publisher in self.publishers.values() {
            publisher.abort();
        }
    }
}
