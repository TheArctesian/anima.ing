//! A revised list of this computer that waits for the hub: the session references (K8 Section
//! 13.1) and the sign-in states (K8 Section 14.2). It rides along with each push until an answer
//! names its revision or a greater one.

use daemon_core::wire::{SessionReferences, SignIns};

/// A list with a revision that the daemon makes greater at each change.
/// The whole lists that ride along until the hub names their revision (K8 Sections 13 and 14).
#[derive(Default)]
pub(super) struct Lists {
    pub(super) session_references: Pending<SessionReferences>,
    pub(super) sign_ins: Pending<SignIns>,
}

impl Lists {
    /// Forgets the lists that a `MALFORMED` batch carried; the next change sends them again.
    pub(super) fn drop_refused(&mut self) {
        self.session_references.drop_refused();
        self.sign_ins.drop_refused();
    }
}

pub(super) trait Revised: Clone {
    fn revision(&self) -> i64;
    /// Whether the hub would take it (K8 Sections 13.1 and 14.2).
    fn fits(&self) -> bool;
}

impl Revised for SessionReferences {
    fn revision(&self) -> i64 {
        self.revision
    }

    fn fits(&self) -> bool {
        SessionReferences::fits(self)
    }
}

impl Revised for SignIns {
    fn revision(&self) -> i64 {
        self.revision
    }

    fn fits(&self) -> bool {
        SignIns::fits(self)
    }
}

/// The newest list that the hub has not taken yet.
pub(super) struct Pending<T> {
    waiting: Option<T>,
}

impl<T> Default for Pending<T> {
    fn default() -> Self {
        Self { waiting: None }
    }
}

impl<T: Revised> Pending<T> {
    /// A newer list takes the place of the one that waits; an older one changes nothing.
    pub(super) fn replace(&mut self, list: T) {
        if self
            .waiting
            .as_ref()
            .is_none_or(|waiting| waiting.revision() < list.revision())
            && list.fits()
        {
            self.waiting = Some(list);
        }
    }

    pub(super) fn outgoing(&self) -> Option<T> {
        self.waiting.clone()
    }

    /// The hub holds the list of `revision`: a list of that revision or an older one waits no
    /// more.
    pub(super) fn acknowledge(&mut self, revision: i64) {
        if self
            .waiting
            .as_ref()
            .is_some_and(|waiting| waiting.revision() <= revision)
        {
            self.waiting = None;
        }
    }

    /// The hub refused the batch as malformed: the list would sink each later batch, so it waits
    /// for the next change.
    pub(super) fn drop_refused(&mut self) {
        self.waiting = None;
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use daemon_core::wire::{
        SessionReference, SessionReferences, SignInCopySwitch, SignInReport, SignInState, SignIns,
    };

    use super::Pending;

    fn list(revision: i64) -> SessionReferences {
        let now = Utc::now();
        SessionReferences {
            revision,
            sessions: vec![SessionReference {
                local_model: None,
                program: "codex".to_owned(),
                id: "abc".to_owned(),
                repository: None,
                title: String::new(),
                started_at: now,
                activity_at: now,
            }],
        }
    }

    #[test]
    fn k8_13_1_a_list_rides_along_until_the_hub_names_its_revision() {
        let mut pending = Pending::<SessionReferences>::default();
        pending.replace(list(5));
        assert_eq!(pending.outgoing().map(|list| list.revision), Some(5));
        pending.acknowledge(4);
        assert_eq!(pending.outgoing().map(|list| list.revision), Some(5));
        pending.acknowledge(6);
        assert!(pending.outgoing().is_none());
    }

    #[test]
    fn k8_13_1_only_a_newer_valid_list_takes_the_place_of_the_waiting_one() {
        let mut pending = Pending::<SessionReferences>::default();
        pending.replace(list(5));
        pending.replace(list(3));
        assert_eq!(pending.outgoing().map(|list| list.revision), Some(5));
        let mut broken = list(9);
        broken.sessions[0].id = "../x".to_owned();
        pending.replace(broken);
        assert_eq!(pending.outgoing().map(|list| list.revision), Some(5));
        pending.replace(list(7));
        assert_eq!(pending.outgoing().map(|list| list.revision), Some(7));
        pending.drop_refused();
        assert!(pending.outgoing().is_none());
    }

    fn states(revision: i64) -> SignIns {
        SignIns {
            revision,
            programs: vec![SignInReport {
                program: "codex".to_owned(),
                state: SignInState::SignedOut,
                copy: SignInCopySwitch::Off,
            }],
        }
    }

    #[test]
    fn k8_14_2_the_sign_in_states_ride_along_until_the_hub_names_their_revision() {
        let mut pending = Pending::<SignIns>::default();
        pending.replace(states(2));
        pending.replace(states(1));
        assert_eq!(pending.outgoing().map(|list| list.revision), Some(2));
        pending.acknowledge(1);
        assert_eq!(pending.outgoing().map(|list| list.revision), Some(2));
        let mut broken = states(3);
        broken.programs[0].program = "Codex!".to_owned();
        pending.replace(broken);
        assert_eq!(pending.outgoing().map(|list| list.revision), Some(2));
        pending.acknowledge(2);
        assert!(pending.outgoing().is_none());
    }
}
