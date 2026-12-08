//! The list of this computer's session references that waits for the hub (K8 Section 13.1): it
//! rides along with each push until an answer names its revision or a greater one.

use daemon_core::wire::{SessionReferences, SessionReferencesReceipt};

/// The newest list that the hub has not taken yet.
#[derive(Default)]
pub(super) struct Pending {
    waiting: Option<SessionReferences>,
}

impl Pending {
    /// A newer list takes the place of the one that waits; an older one changes nothing.
    pub(super) fn replace(&mut self, list: SessionReferences) {
        if self
            .waiting
            .as_ref()
            .is_none_or(|waiting| waiting.revision < list.revision)
            && list.fits()
        {
            self.waiting = Some(list);
        }
    }

    pub(super) fn outgoing(&self) -> Option<SessionReferences> {
        self.waiting.clone()
    }

    /// The hub holds `receipt`: a list of that revision or an older one waits no more.
    pub(super) fn acknowledge(&mut self, receipt: SessionReferencesReceipt) {
        if self
            .waiting
            .as_ref()
            .is_some_and(|waiting| waiting.revision <= receipt.revision)
        {
            self.waiting = None;
        }
    }

    /// The hub refused the batch as malformed: the list would sink each later batch, so it waits
    /// for the next change of the sessions.
    pub(super) fn drop_refused(&mut self) {
        self.waiting = None;
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use daemon_core::wire::{SessionReference, SessionReferences, SessionReferencesReceipt};

    use super::Pending;

    fn list(revision: i64) -> SessionReferences {
        let now = Utc::now();
        SessionReferences {
            revision,
            sessions: vec![SessionReference {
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
        let mut pending = Pending::default();
        pending.replace(list(5));
        assert_eq!(pending.outgoing().map(|list| list.revision), Some(5));
        pending.acknowledge(SessionReferencesReceipt { revision: 4 });
        assert_eq!(pending.outgoing().map(|list| list.revision), Some(5));
        pending.acknowledge(SessionReferencesReceipt { revision: 6 });
        assert!(pending.outgoing().is_none());
    }

    #[test]
    fn k8_13_1_only_a_newer_valid_list_takes_the_place_of_the_waiting_one() {
        let mut pending = Pending::default();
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
}
