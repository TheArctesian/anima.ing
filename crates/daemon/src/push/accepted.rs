//! What the pusher does with the hub's `Accepted` of a batch (K8 Section 8.2): the account
//! salt, the receipts of the lists that the hub holds now, the screen-sharing setup and the keys.

use chrono::{DateTime, Utc};
#[cfg(target_os = "linux")]
use daemon_core::wire::DaemonToken;
use daemon_core::wire::{Batch, PushAccepted};

use super::Pusher;
use super::accounts::HubTakes;
use crate::keys::keeper::Asking;

impl Pusher {
    /// Acts on what the hub's `Accepted` of `batch` names: the salt, the lists it holds now, the
    /// screen-sharing setup and the keys.
    pub(super) async fn follow_accepted(
        &mut self,
        batch: &Batch,
        accepted: Option<PushAccepted>,
        now: DateTime<Utc>,
    ) {
        #[cfg(target_os = "linux")]
        self.update_accepted();
        let Some(accepted) = accepted else {
            // K8: a 204 renews neither lookup nor discovery.
            self.witness = anima_location::Witness::default();
            self.estimate = anima_location::Estimate::default();
            return;
        };
        #[cfg(target_os = "linux")]
        if let (Some(updates), Some(instruction)) = (&mut self.updates, &accepted.update)
            && let Some(token) = DaemonToken::parse(self.credential.token.expose())
        {
            updates.follow(instruction, self.hub.clone(), token);
        }
        if let Some(request) = &accepted.browse_folders
            && request.valid()
        {
            self.browse.send_replace(Some(request.clone()));
        }
        if let Some(policy) = &accepted.storage_folders
            && policy.valid()
            && self.folders.borrow().as_ref() != Some(policy)
        {
            self.announced.storage = None;
            self.folders.send_replace(Some(policy.clone()));
        }
        self.follow_location(batch, &accepted, now);
        self.follow_key((accepted.rotate_key, accepted.hub));
        self.usage.take_salt(accepted.account_salt.as_deref());
        if accepted.account_salt.is_some() {
            // Absent beside the salt means an older hub (K8 Section 8.2).
            self.usage.take_support(HubTakes {
                profiles: accepted.account_profiles == Some(true),
                handles: accepted.profile_handles == Some(true),
            });
        }
        #[cfg(unix)]
        if let Some(receipt) = accepted.session_references {
            self.revised
                .session_references
                .acknowledge(receipt.revision);
        }
        #[cfg(unix)]
        if let Some(receipt) = accepted.sign_ins {
            self.revised.sign_ins.acknowledge(receipt.revision);
        }
        #[cfg(unix)]
        self.accept_thread_summaries(batch, &accepted).await;
        #[cfg(target_os = "linux")]
        self.follow_screen_sharing(&accepted, now).await;
        self.follow_keys(accepted, now).await;
    }

    fn follow_location(&mut self, batch: &Batch, accepted: &PushAccepted, now: DateTime<Utc>) {
        self.witness
            .follow(accepted.location_scope.map(|s| s.0), now);
        self.witness.advertise(
            accepted.location_sharing == Some(true) && accepted.location_enabled == Some(true),
            batch.location_network,
            now,
        );
        self.estimate.follow(accepted.request_estimate, now);
        if let Some(enabled) = accepted.location_enabled {
            self.location_disabled = !enabled;
            if let Some(receiver) = &self.location {
                receiver.policy(self.device, enabled);
            }
        }
        if accepted.retry_location != Some(true)
            && batch.location.is_some()
            && let Some(receiver) = &mut self.location
        {
            receiver.acknowledge();
        }
    }

    /// Updates the key cache from the hub's `Accepted`, when it named the keys.
    pub(super) async fn follow_keys(&mut self, accepted: PushAccepted, now: DateTime<Utc>) {
        let (Some(keys), Some(current)) = (&mut self.keys, accepted.keys) else {
            return;
        };
        let asking = Asking {
            hub: &self.hub,
            token: &self.credential.token,
            device: self.device,
        };
        keys.follow(asking, &current, now).await;
    }
}
