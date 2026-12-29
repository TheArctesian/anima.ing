//! Decisions for a locked mobile enrollment slot (M7-2, R-923).
//!
//! The caller authenticates the phone and verifies the install proof before constructing
//! a binding. A handle ID names one immutable binding, including its alert key. The sealed
//! handle and keys stay outside this module. No decision here grants access to a phone.

use chrono::{DateTime, Utc};

use crate::ids::{DeviceId, MobileEnrollmentId, MobileHandleId, OperatorId};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    AppleSandbox,
    AppleProduction,
    Android,
}

/// Derived from the authenticated session and verified platform.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub owner: OperatorId,
    pub phone: DeviceId,
    pub environment: Environment,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    pub slot: Slot,
    pub handle: MobileHandleId,
    pub expires: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Enrollment {
    pub id: MobileEnrollmentId,
    pub binding: Binding,
}

/// Read under the same lock as the active enrollment. Keep revoked IDs until expiry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Current {
    pub slot: Slot,
    pub active: Option<Enrollment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Change {
    Reject,
    Existing(MobileEnrollmentId),
    /// Persist the fresh generation and enqueue any revocation in one transaction.
    Install {
        revoke: Option<MobileHandleId>,
    },
}

impl Current {
    /// The proof verifier supplies the binding. The store checks the revocation set for
    /// this handle in the same transaction, including after sign-out.
    #[must_use]
    pub fn enroll(self, binding: Binding, revoked: bool, now: DateTime<Utc>) -> Change {
        if revoked || binding.slot != self.slot || binding.expires <= now {
            return Change::Reject;
        }
        let Some(old) = self.active else {
            return Change::Install { revoke: None };
        };
        if old.binding == binding {
            return Change::Existing(old.id);
        }
        if old.binding.slot != self.slot || old.binding.handle == binding.handle {
            return Change::Reject;
        }
        Change::Install {
            revoke: Some(old.binding.handle),
        }
    }

    /// Repeated revocation and delayed provider invalidation leave a replacement alone.
    #[must_use]
    pub fn revoke(self, id: MobileEnrollmentId) -> Option<MobileHandleId> {
        self.active
            .filter(|entry| entry.id == id && entry.binding.slot == self.slot)
            .map(|entry| entry.binding.handle)
    }

    /// Recheck authorization and the exact generation before each attempt, including retries.
    #[must_use]
    pub fn destination(
        self,
        id: MobileEnrollmentId,
        authorized: bool,
        now: DateTime<Utc>,
    ) -> Option<MobileHandleId> {
        let entry = self.active?;
        (authorized
            && entry.id == id
            && entry.binding.slot == self.slot
            && now < entry.binding.expires)
            .then_some(entry.binding.handle)
    }
}
