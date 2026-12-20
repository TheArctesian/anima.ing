//! The member `graphicsProcessors` of the newest claim of each device whose `applications` is
//! `on` (K10 Section 4, version 0.12; task H281, R-916). A claim whose `applications` is `off`,
//! as the model and runner claims of the same daemon are, changes nothing (as R-827 rules for
//! `publicPorts`). The hub keeps it in its memory only: after a start of the hub a device has no
//! such claim until it claims again, and the claim of a paired machine comes each 10 seconds. The
//! catalogue reads it; no claim gives `compose.yaml`, which is always permitted.

use std::{
    collections::HashMap,
    sync::{Arc, Mutex, PoisonError},
};

use chrono::{DateTime, Utc};
use daemon_core::wire::{Claim, Switch};

use crate::{ids::DeviceId, work::jobs::placement::FRESH};

/// The member `graphicsProcessors` of a claim; `None` when the claim has none.
pub type Member = Option<Switch>;

type Newest = HashMap<DeviceId, (Member, DateTime<Utc>)>;

/// The newest claim of each device whose `applications` is `on`. One value for the whole hub: the
/// claim route writes it after its transaction commits, and the schema reads it.
#[derive(Clone, Default)]
pub struct GraphicsClaims(Arc<Mutex<Newest>>);

impl GraphicsClaims {
    /// Keeps the member of the committed claim of `device` at `at`, in place of each earlier one,
    /// when its `applications` is `on`; any other claim changes nothing.
    pub(crate) fn record(&self, device: DeviceId, claim: &Claim, at: DateTime<Utc>) {
        if claim.applications != Switch::On {
            return;
        }
        // A map of copied values is whole after any panic, so a poisoned lock is still read.
        let mut newest = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if newest.get(&device).is_none_or(|(_, kept)| *kept <= at) {
            newest.insert(device, (claim.graphics_processors, at));
        }
    }

    /// The member of the newest claim of `device` whose `applications` is `on`; `None` when that
    /// claim is older at `now` than the freshness of an advertisement of `application_apply`, or
    /// when there is none.
    #[must_use]
    pub fn fresh(&self, device: DeviceId, now: DateTime<Utc>) -> Option<Member> {
        let newest = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        newest
            .get(&device)
            .and_then(|(member, at)| (*at >= now - FRESH).then_some(*member))
    }
}
