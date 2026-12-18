//! The complete announcements and buffered points for one push.

use chrono::{DateTime, TimeDelta, Utc};

use super::{Pusher, inventory};
use daemon_core::wire::{Announcements, Batch, ContainerUsageBatch, DaemonBuild, Updater};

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
        batch.location_network = self.witness.report(now);
        if batch.location_network.is_some() && !inventory::fits(batch) {
            batch.location_network = None;
        }
    }

    pub(super) fn batch(&mut self, count: usize) -> Batch {
        let announced = Announcements {
            agent_usage: self.usage.outgoing(),
            #[cfg(unix)]
            agent_threads: self.thread_summaries.outgoing(self.marks.as_ref()),
            ..self.announced.clone()
        };
        let mut batch = signed(
            Batch::new(
                self.device,
                self.backlog.batch().first(count).points(),
                announced,
            ),
            self.updater,
        );
        if let Some(keys) = &self.keys {
            batch = batch.with_keys(keys.held());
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

// What each batch says about this program: its release version, its commit, its architecture
// and how it is replaced (R-122, R-897, ROL-051).

/// The release version, which `build.rs` sets only for a build with `ANIMA_VERSION`. Without it
/// the batch sends no `daemonVersion` and says that the version is unknown, never the crate
/// version (ROL-051).
const RELEASE: Option<&str> = option_env!("ANIMA_DAEMON_RELEASE");

/// The source commit, which `build.rs` sets only for a build with `ANIMA_COMMIT`.
const COMMIT: Option<&str> = option_env!("ANIMA_DAEMON_COMMIT");

/// No release installs the second unit of ROL-015 yet (tasks U6 and U28), so this program
/// cannot update itself; the check of that unit replaces this value when it exists.
const SECOND_UNIT: bool = false;

/// The updater of a machine whose `/etc/os-release` names `distribution` (AOS-030).
pub(super) fn updater(distribution: Option<&str>) -> Updater {
    Updater::of(distribution, SECOND_UNIT)
}

/// `batch`, signed with the build of this program and its release version when it has one.
pub(super) fn signed(batch: Batch, updater: Updater) -> Batch {
    batch.from_daemon(DaemonBuild::of(RELEASE, COMMIT, updater), RELEASE)
}
