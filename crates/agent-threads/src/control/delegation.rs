//! Stable identities and states for a delegated start, independent of the holder connection.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

const MAX_SAVED_STARTS: usize = 1_024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StartState {
    /// The runner saved the identity before dispatch. The result may still be unknown.
    Reserved,
    Started,
    Refused,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StartReceipt {
    pub owner: Uuid,
    pub child: Uuid,
    pub state: StartState,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SavedStart {
    receipt: StartReceipt,
    fingerprint: [u8; 32],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reservation {
    Fresh(StartReceipt),
    Existing(StartReceipt),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReserveError {
    BadIdentity,
    Conflict,
    Full,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct DelegatedStarts(BTreeMap<Uuid, SavedStart>);

impl DelegatedStarts {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    #[must_use]
    pub fn contains_request(&self, request: Uuid) -> bool {
        self.0.contains_key(&request)
    }

    /// Reserve an identity before an operation that can make a worktree, process or prompt.
    ///
    /// # Errors
    /// A request cannot reuse an identity with a different owner or a different brief/scope.
    /// The supplied child ID must be independently allocated for a first reservation.
    pub fn reserve(
        &mut self,
        owner: Uuid,
        request: Uuid,
        fingerprint: [u8; 32],
        child: Uuid,
    ) -> Result<Reservation, ReserveError> {
        if owner.is_nil() || request.is_nil() || child.is_nil() || owner == child {
            return Err(ReserveError::BadIdentity);
        }
        if let Some(saved) = self.0.get(&request) {
            return (saved.receipt.owner == owner && saved.fingerprint == fingerprint)
                .then_some(Reservation::Existing(saved.receipt))
                .ok_or(ReserveError::Conflict);
        }
        if self.0.len() >= MAX_SAVED_STARTS {
            return Err(ReserveError::Full);
        }
        if self.0.values().any(|saved| saved.receipt.child == child) {
            return Err(ReserveError::Conflict);
        }
        let receipt = StartReceipt {
            owner,
            child,
            state: StartState::Reserved,
        };
        self.0.insert(
            request,
            SavedStart {
                receipt,
                fingerprint,
            },
        );
        Ok(Reservation::Fresh(receipt))
    }

    /// Resolve the attempt only from a definitive holder or runner receipt for that child.
    pub fn finish(&mut self, child: Uuid, state: StartState) -> bool {
        if state == StartState::Reserved {
            return false;
        }
        let Some(saved) = self
            .0
            .values_mut()
            .find(|saved| saved.receipt.child == child)
        else {
            return false;
        };
        if saved.receipt.state != StartState::Reserved {
            return saved.receipt.state == state;
        }
        saved.receipt.state = state;
        true
    }

    #[must_use]
    pub fn count(&self, owner: Uuid) -> usize {
        self.0
            .values()
            .filter(|saved| {
                saved.receipt.owner == owner && saved.receipt.state != StartState::Refused
            })
            .count()
    }

    #[must_use]
    pub fn owner_of(&self, child: Uuid) -> Option<Uuid> {
        self.0
            .values()
            .find(|saved| saved.receipt.child == child)
            .map(|saved| saved.receipt.owner)
    }

    pub fn children(&self, owner: Uuid) -> impl Iterator<Item = StartReceipt> + '_ {
        self.0.values().filter_map(move |saved| {
            (saved.receipt.owner == owner && saved.receipt.state == StartState::Started)
                .then_some(saved.receipt)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lost_answer_keeps_the_same_reserved_child_after_restart() {
        let mut former = DelegatedStarts::default();
        let owner = Uuid::from_u128(1);
        let request = Uuid::from_u128(2);
        let child = Uuid::from_u128(3);
        let other = Uuid::from_u128(4);
        let Reservation::Fresh(reserved) = former.reserve(owner, request, [5; 32], child).unwrap()
        else {
            panic!("new reservation");
        };
        let bytes = serde_json::to_vec(&former).unwrap();
        let mut later: DelegatedStarts = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(
            later.reserve(owner, request, [5; 32], other),
            Ok(Reservation::Existing(reserved))
        );
        assert_eq!(
            later.reserve(other, request, [5; 32], child),
            Err(ReserveError::Conflict)
        );
        assert_eq!(
            later.reserve(owner, request, [6; 32], child),
            Err(ReserveError::Conflict)
        );
        assert_eq!(later.children(owner).count(), 0);
        assert!(later.finish(child, StartState::Started));
        assert!(!later.finish(child, StartState::Refused));
        assert_eq!(
            later
                .children(owner)
                .map(|start| start.child)
                .collect::<Vec<_>>(),
            [child]
        );
        assert_eq!(later.children(other).count(), 0);
    }
}
