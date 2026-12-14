//! The pusher's renewal of its token (MET-013, K8 Section 5): the new token is stored first and only then used.

use chrono::{DateTime, Utc};
use daemon_core::wire::Renewed;

use super::unstored::{self, Stored};
use super::{Pusher, renewal};
use crate::hub::answer::Answer;
use crate::keychain_wait;
use crate::keys::keeper::Keeper;
use crate::report;
use crate::token_store::Credential;

impl Pusher {
    /// While the save of a renewed token waits in the Keychain, only that save is tried again (R-322).
    pub(super) async fn renew_if_due(&mut self, now: DateTime<Utc>) {
        // The renewal needs the signature of a `confirmed` key, so a daemon with no key at the
        // hub gives it first (K8 Section 12).
        self.offer_key_once().await;
        if let Some(unstored) = self.unstored.take() {
            let store = self.store.clone();
            let stored = keychain_wait::off_loop(move || {
                unstored.retry(now, |next| store.save(next), || store.load())
            })
            .await;
            self.settle(stored);
            return;
        }
        let rested = self
            .renewal_tried
            .is_none_or(|tried| now - tried >= renewal::MIN_GAP);
        let rotate = self.rotation_asked() && rested;
        if !rotate && !renewal::due(self.credential.expires_at, now, self.renewal_tried) {
            return;
        }
        self.renewal_tried = Some(now);
        let key = self.next_key();
        match self.hub.renew(&self.credential.token, key).await {
            Answer::Accepted(renewed) => self.keep_renewed(renewed, now).await,
            Answer::Refused(code) => report::renewal_refused(code),
            Answer::Failed(cause) => report::renewal_failed(cause),
        }
    }

    async fn keep_renewed(&mut self, renewed: Renewed, now: DateTime<Utc>) {
        let hub = self.credential.hub.clone();
        let next = Credential::received(renewed.token, renewed.expires_at, hub, now);
        let store = self.store.clone();
        let stored =
            keychain_wait::off_loop(move || unstored::store(next, now, |next| store.save(next)))
                .await;
        self.settle(stored);
    }

    fn settle(&mut self, stored: Stored) {
        match stored {
            Stored::Yes(next) => {
                self.credential = next;
                self.key_renewed();
                report::renewed();
            }
            Stored::Later(unstored) => self.unstored = Some(unstored),
            Stored::Waits { unstored, first } => {
                if first {
                    report::renewal_waits();
                }
                self.unstored = Some(unstored);
            }
            Stored::Unsure(unstored, error) => {
                report::renewal_unsure(&error);
                self.unstored = Some(unstored);
            }
            Stored::No(error) => report::renewal_not_stored(&error),
        }
    }

    pub(super) fn show_waits(&mut self) {
        let waits = self.unstored.is_some() || self.keys.as_ref().is_some_and(Keeper::waits);
        if waits == self.marked {
            return;
        }
        self.marked = waits;
        if let Some(home) = &self.marks
            && let Err(error) = keychain_wait::mark(home, waits)
        {
            report::keychain_mark_refused(&error);
        }
    }

    /// When the token store holds another token than the one in use, issued by the same hub,
    /// takes it and resumes. A token bound to another hub is never taken: it would be sent
    /// to this one. A renewed token whose save waited goes with it: the store holds either
    /// that token, stored late, or a newer one.
    pub(super) async fn adopt_changed_token(&mut self) -> bool {
        let store = self.store.clone();
        let Ok(Some(stored)) = keychain_wait::off_loop(move || store.load()).await else {
            return false;
        };
        if stored.hub != self.credential.hub || stored.token.hash() == self.credential.token.hash()
        {
            return false;
        }
        self.credential = stored;
        self.stopped_until = None;
        self.unstored = None;
        report::token_store_changed();
        true
    }
}
