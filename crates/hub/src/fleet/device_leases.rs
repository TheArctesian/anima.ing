//! Clock-injected lease store rules for Code device leases (TH138).

use std::collections::HashMap;

use uuid::Uuid;

use crate::ids::{OperatorId, TokenId};

mod authority;
mod enrollment;
pub mod input;
mod model;
mod phone;
mod requests;
mod rules;
pub mod store;
mod work;

pub use authority::{Caller, Holder, HolderKind};
pub(crate) use enrollment::{
    Enrollment, PhoneOffer, PhoneOffers, SelectionRequest, accept_enrollment_in,
};
pub use model::{
    Attention, Audit, AuditKind, End, EndReason, Error, Kind, Lease, LeaseScope, ListedLease,
    Platform, Policy, Request, Spec, Stage, View,
};
pub use phone::EnrolledPhone;
pub(crate) use store::ready_in;
pub use store::{due, edit_in, lock_in};
pub use work::{Attempt, Claim, PrepareOutcome, Progress, QueueWork, ReclaimOutcome, Worker};

use enrollment::EnrolledRequest;
use phone::Phone;
use requests::RecordedRequest;

/// The lease and request rows used by the transition rules. Each method is a single mutation
/// of these rows. A persistent adapter must hold the corresponding transaction through it.
#[derive(Debug, Default)]
pub struct LeaseBook {
    policy: Policy,
    leases: HashMap<Uuid, Lease>,
    requests: HashMap<(OperatorId, TokenId, Uuid), RecordedRequest>,
    phones: HashMap<(OperatorId, Uuid), Phone>,
    enrollments: HashMap<(OperatorId, Uuid), EnrolledRequest>,
    audit: Vec<Audit>,
}

impl LeaseBook {
    #[must_use]
    pub fn new(policy: Policy) -> Self {
        Self {
            policy,
            ..Self::default()
        }
    }

    /// Audit receipts for the owning account. Authentication happens at the caller boundary.
    pub fn audit(&self, caller: &Caller) -> impl Iterator<Item = &Audit> {
        let account = caller.holder().account;
        let token = caller.holder().token;
        let operator = caller.is_operator();
        self.audit.iter().filter(move |event| {
            event.holder.account == account && (operator || event.holder.token == token)
        })
    }
}

#[cfg(test)]
mod tests;
