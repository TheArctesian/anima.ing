//! The member `graphicsProcessors` of the newest claim of each device whose `applications` is
//! `on` (K10 Section 4, version 0.12; task H281, R-916). A claim whose `applications` is `off`,
//! as the model and runner claims of the same daemon are, changes nothing (as R-827 rules for
//! `publicPorts`). The hub keeps it in its memory only: after a start of the hub a device has no
//! such claim until it claims again, and the claim of a paired machine comes each 10 seconds. The
//! catalogue reads it; no claim gives `compose.yaml`, which is always permitted.

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
};

use chrono::{DateTime, Utc};
use daemon_core::wire::{Claim, Switch};

use crate::{ids::DeviceId, work::jobs::placement::FRESH};

/// The member `graphicsProcessors` of a claim; `None` when the claim has none.
pub type Member = Option<Switch>;

struct Reading {
    member: Member,
    at: DateTime<Utc>,
    sequence: u64,
}

type Newest = HashMap<DeviceId, Reading>;

/// The newest claim of each device whose `applications` is `on`. One value for the whole hub: the
/// claim route writes it after its transaction commits, and the schema reads it.
#[derive(Clone, Default)]
pub struct GraphicsClaims {
    newest: Arc<Mutex<Newest>>,
    sequence: Arc<AtomicU64>,
}

impl GraphicsClaims {
    /// Call under the device lock. Publish only after commit. Sequence numbers preserve
    /// lock order even if the hub clock has the same reading for both claims (H307).
    pub(crate) fn pending(
        &self,
        device: DeviceId,
        claim: &Claim,
        at: DateTime<Utc>,
    ) -> impl FnOnce() + use<> {
        let enabled = claim.applications == Switch::On;
        let newest = Arc::clone(&self.newest);
        let reading = Reading {
            member: claim.graphics_processors,
            at,
            sequence: self.sequence.fetch_add(1, Ordering::Relaxed),
        };
        move || {
            if !enabled {
                return;
            }
            let mut newest = newest.lock().unwrap_or_else(PoisonError::into_inner);
            if newest
                .get(&device)
                .is_none_or(|kept| kept.sequence < reading.sequence)
            {
                newest.insert(device, reading);
            }
        }
    }

    /// The member of the newest claim of `device` whose `applications` is `on`; `None` when that
    /// claim is older at `now` than the freshness of an advertisement of `application_apply`, or
    /// when there is none.
    #[must_use]
    pub fn fresh(&self, device: DeviceId, now: DateTime<Utc>) -> Option<Member> {
        let newest = self.newest.lock().unwrap_or_else(PoisonError::into_inner);
        newest
            .get(&device)
            .and_then(|reading| (reading.at >= now - FRESH).then_some(reading.member))
    }
}
