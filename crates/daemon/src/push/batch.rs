//! The complete announcements and buffered points for one push.

use std::sync::atomic::Ordering;

use chrono::{DateTime, TimeDelta, Utc};

use super::{Pusher, inventory};
use daemon_core::wire::{
    Announcements, Batch, BatchMachineCheck, BatchOsUpdate, ContainerUsageBatch, DaemonBuild,
    Updater,
};

const SAMPLE_AHEAD: TimeDelta = TimeDelta::seconds(60);

/// What the image of Anima OS says of its updater and of its checks.
#[derive(Default)]
pub(super) struct OsReports {
    pub(super) update: Option<BatchOsUpdate>,
    pub(super) checks: Option<BatchMachineCheck>,
}

impl Pusher {
    pub(crate) fn runtime_target(&self) -> crate::runtime::HubTarget {
        crate::runtime::HubTarget {
            hub: self.hub.clone(),
            device: self.device,
            origin: self.credential.hub.clone(),
            tokens: self.store.clone(),
            #[cfg(unix)]
            keeps_grok: self.keeps_grok.clone(),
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
        let mut pusher = Self { updates, ..self };
        pusher.set_updater();
        pusher
    }

    /// The distribution of this machine (its `/etc/os-release`), and the updater that it gives.
    pub(super) fn announce_distribution(&mut self, id: String) {
        self.announced.distribution = Some(id);
        self.set_updater();
    }

    /// The updater of this machine from its distribution and its second unit (R-897, AOS-030).
    /// On Anima OS the image replaces the daemon, so it fetches no update (AOS-026).
    fn set_updater(&mut self) {
        #[cfg(target_os = "linux")]
        let second_unit = self.updates.is_some();
        #[cfg(not(target_os = "linux"))]
        let second_unit = false;
        self.updater = Updater::of(self.announced.distribution.as_deref(), second_unit);
        #[cfg(target_os = "linux")]
        if self.updater == Updater::AnimaOs {
            self.updates = None;
        }
    }

    /// After a push that the hub accepted: the mark of this daemon's own check (ROL-029).
    #[cfg_attr(
        not(target_os = "linux"),
        expect(
            clippy::unused_self,
            reason = "the second unit, and so its check mark, is on Linux only"
        )
    )]
    pub(super) fn update_accepted(&mut self) {
        #[cfg(target_os = "linux")]
        if let Some(updates) = &mut self.updates {
            updates.accepted();
        }
    }

    /// After a `MALFORMED` batch: each list and report that rode along with it waits for its next
    /// change, so that it does not sink the batches after it (K8 Section 4).
    pub(super) fn forget_malformed(&mut self, keep_inventory: bool) {
        self.clear_announcements(keep_inventory);
        self.os_reports = OsReports::default();
        self.usage.done();
        // An older hub in place of the one that named Grok; its next answer says it again.
        self.keeps_grok.store(false, Ordering::Relaxed);
        #[cfg(unix)]
        self.revised.drop_refused();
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

    /// The two reports go in every batch, because the hub reads an absent one as "none". Only the
    /// daemon of Anima OS sends them; from any other they are `MALFORMED`.
    pub(super) fn include_os_reports(&self, batch: &mut Batch) {
        if self.updater == Updater::AnimaOs {
            batch.os_update.clone_from(&self.os_reports.update);
            batch.machine_check.clone_from(&self.os_reports.checks);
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
            agent_threads: self
                .thread_summaries
                .outgoing(self.marks.as_ref(), self.keeps_grok.load(Ordering::Relaxed)),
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
        batch.keep_awake = self.keep_awake.member();
        if let Some(keys) = &self.keys {
            batch = batch.with_keys(keys.held());
        }
        #[cfg(target_os = "linux")]
        if let Some(updates) = &self.updates {
            batch = batch.with_update(updates.member());
        }
        self.include_os_reports(&mut batch);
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

/// `batch`, signed with the build of this program and its release version when it has one.
pub(super) fn signed(batch: Batch, updater: Updater) -> Batch {
    batch.from_daemon(DaemonBuild::of(RELEASE, COMMIT, updater), RELEASE)
}
