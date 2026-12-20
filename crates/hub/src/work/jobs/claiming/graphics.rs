//! The member `graphicsProcessors` of the newest claim of each device (K10 Section 4, version
//! 0.12; task H281, R-916). The hub keeps it in its memory only: after a start of the hub a device
//! has no newest claim until it claims again, and the claim of a machine comes each 10 seconds
//! while it is paired. The catalogue reads it; no claim gives `compose.yaml`, which is always
//! permitted.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

use chrono::{DateTime, Utc};
use daemon_core::wire::{Claim, Switch};

use crate::{ids::DeviceId, work::jobs::placement::FRESH};

/// What the newest claim of a device said: `applications` and `graphicsProcessors`.
pub type Claimed = (Switch, Option<Switch>);

type Newest = HashMap<DeviceId, (Claimed, DateTime<Utc>)>;

/// The newest claim of each device. One value for the whole hub: the claim route writes it and
/// the schema reads it. A claim route with no such value writes to one of its own.
#[derive(Clone, Default)]
pub struct GraphicsClaims(Arc<Mutex<Newest>>);

impl GraphicsClaims {
    /// Keeps what the claim of `device` at `at` says, in place of each earlier claim.
    pub(crate) fn record(&self, device: DeviceId, claim: &Claim, at: DateTime<Utc>) {
        // A map of copied values is whole after any panic, so a poisoned lock is still read.
        let mut newest = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if newest.get(&device).is_none_or(|(_, kept)| *kept <= at) {
            let claimed = (claim.applications, claim.graphics_processors);
            newest.insert(device, (claimed, at));
        }
    }

    /// What the newest claim of `device` said; `None` when it is older at `now` than the
    /// freshness of an advertisement of `application_apply`, or when there is none.
    #[must_use]
    pub fn fresh(&self, device: DeviceId, now: DateTime<Utc>) -> Option<Claimed> {
        let newest = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        newest
            .get(&device)
            .and_then(|(claimed, at)| (*at >= now - FRESH).then_some(*claimed))
    }
}
