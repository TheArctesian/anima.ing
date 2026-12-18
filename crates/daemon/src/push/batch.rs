//! The complete announcements and buffered points for one push.

use chrono::{DateTime, TimeDelta, Utc};

use super::{Pusher, VERSION, inventory};
use daemon_core::wire::{Announcements, Batch, ContainerUsageBatch};

const SAMPLE_AHEAD: TimeDelta = TimeDelta::seconds(60);

impl Pusher {
    pub(crate) fn runtime_target(&self) -> crate::runtime::HubTarget {
        crate::runtime::HubTarget {
            hub: self.hub.clone(),
            device: self.device,
            origin: self.credential.hub.clone(),
            tokens: self.store.clone(),
        }
    }

    /// The same pusher, which puts [`MARK`](crate::keychain_wait::MARK) in `home` while the
    /// save of a renewed token or a call of the key store waits for the person in the
    /// Keychain (R-322).
    #[must_use]
    pub fn with_marks(self, home: crate::config::home::Home) -> Self {
        Self {
            location: super::location::Receiver::open(&home),
            marks: Some(home),
            ..self
        }
    }

    /// The same pusher with the update of this daemon: each batch says what it is (K8 Section
    /// 8.1), and each answer that tells a version starts its fetch.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn with_updates(self, updates: Option<crate::update::fetch::Updates>) -> Self {
        Self { updates, ..self }
    }

    /// After a push that the hub accepted: the mark of this daemon's own check (ROL-029).
    pub(super) fn update_accepted(&mut self) {
        #[cfg(target_os = "linux")]
        if let Some(updates) = &mut self.updates {
            updates.accepted();
        }
    }

    pub(super) fn replace_containers(&mut self, sample: ContainerUsageBatch) {
        if self
            .containers
            .as_ref()
            .is_none_or(|waiting| sample.at > waiting.at || waiting.at - sample.at > SAMPLE_AHEAD)
        {
            self.containers = Some(sample);
        }
    }

    pub(super) fn include_samples(&mut self, batch: &mut Batch, now: DateTime<Utc>) {
        if self.containers.as_ref().is_some_and(|sample| {
            now - sample.at > TimeDelta::hours(1) || sample.at - now > SAMPLE_AHEAD
        }) {
            self.containers = None;
        }
        if let Some(sample) = &self.containers {
            batch.containers = Some(sample.clone());
            if !inventory::fits(batch) {
                batch.containers = None;
            }
        }
        self.include_location(batch, now);
    }

    pub(super) fn batch(&mut self, count: usize) -> Batch {
        let announced = Announcements {
            agent_usage: self.usage.outgoing(),
            #[cfg(unix)]
            agent_threads: self.thread_summaries.outgoing(self.marks.as_ref()),
            ..self.announced.clone()
        };
        let mut batch = Batch::new(
            self.device,
            self.backlog.batch().first(count).points(),
            announced,
        )
        .from_daemon(VERSION);
        if let Some(keys) = &self.keys {
            batch = batch.with_keys(keys.held());
        }
        #[cfg(target_os = "linux")]
        if let Some(updates) = &self.updates {
            batch = batch.with_update(updates.member());
        }
        #[cfg(unix)]
        {
            batch.session_references = self.revised.session_references.outgoing();
            batch.sign_ins = self.revised.sign_ins.outgoing();
        }
        if let Some(report) = &mut batch.storage
            && let Some(policy) = self.folders.borrow().as_ref()
        {
            for folder in &mut report.folders {
                if !policy.enabled(&folder.path) {
                    folder.mount = None;
                    folder.bytes = None;
                }
            }
        }
        if batch.storage.is_some() && !inventory::fits(&batch) {
            batch.storage = None;
        }
        batch
    }
}
