//! The daemon's buffer and its pushes: points wait here until the hub accepts them (MET-013,
//! MET-014, K8 Sections 5 to 7). The decisions are in [`pacing`](crate::push::pacing),
//! [`renewal`](crate::push::renewal) and [`answer`](crate::hub::answer); this module carries them out and
//! logs the changes of state (never a token or a body, LOG-007).

mod accepted;
pub mod accounts;
mod batch;
mod device_key;
mod inventory;
#[path = "push/location/receiver.rs"]
pub(crate) mod location;
pub mod pacing;
pub mod renewal;
mod renewing;
#[cfg(unix)]
mod revised;
#[cfg(target_os = "linux")]
mod screen_sharing;
#[cfg(all(test, target_os = "linux"))]
mod tests;
#[cfg(unix)]
mod thread_summaries;
pub mod unstored;
pub mod usage;

use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::hardware::Hardware;
use daemon_core::points::{BATCH_POINTS, Backlog, Point};
use daemon_core::wire::{
    Announcements, BatchBattery, BatchDrive, BatchGpu, BatchInterface, BatchInventory,
    ContainerUsageBatch, RefusalCode,
};
use uuid::Uuid;

use crate::config::home::Home;
use crate::hub::HubClient;
use crate::hub::answer::Answer;
use crate::keys::keeper::Keeper;

use crate::report;
use crate::sampling::agent_usage::UsageReport;
use crate::token_store::{Credential, TokenStore};
use pacing::{Action, Backoff, RHYTHM};
use unstored::Unstored;
use usage::UsageBacklog;

/// What the sampling side hands the pusher.
pub enum Event {
    Point(Point),
    /// The GPUs found at start or at a discovery; sent in the next batch (K8 Section 4).
    Gpus(Vec<BatchGpu>),
    Storage(daemon_core::wire::StorageReport),
    /// The drives read at start or after a change; sent in the next batch (MET-027).
    Drives(Vec<BatchDrive>),
    /// The batteries read at start or after one came, went or changed its state (MET-032).
    Batteries(Vec<BatchBattery>),
    /// The network interfaces read at start or after a change (RA-075, TRL-004).
    NetworkInterfaces(Vec<BatchInterface>),
    /// The tool inventory probed at start or after a change; sent in the next batch (CAP-027).
    Inventory(BatchInventory),
    /// The hardware values read with the inventory; sent in the next batch (CAP-032).
    Hardware(Hardware),
    /// The newest Docker cgroup observation (R-820).
    Containers(ContainerUsageBatch),
    Distribution(String),
    /// The daemon's agent usage state and the session days that changed (AIS-019).
    AgentUsage(UsageReport),
    #[cfg(unix)]
    ThreadSummaries(
        Option<(
            daemon_core::wire::ThreadSummaries,
            crate::config::agent_usage::UsageSettings,
            std::collections::BTreeSet<Uuid>,
        )>,
    ),
    /// The whole list of this computer's agent sessions, when it changed (K8 Section 13.1).
    #[cfg(unix)]
    SessionReferences(daemon_core::wire::SessionReferences),
    /// The sign-in state of each agent program, when it changed (K8 Section 14.2).
    #[cfg(unix)]
    SignIns(daemon_core::wire::SignIns),
    /// The newest report of the updater of Anima OS, or none when its status cannot be read
    /// (K8 Section 4 `osUpdate`, R-905).
    OsUpdate(Option<daemon_core::wire::BatchOsUpdate>),
    /// The newest checks of this machine, or none when its image gives none (K8 Section 4
    /// `machineCheck`, AOS-048).
    MachineCheck(Option<daemon_core::wire::BatchMachineCheck>),
}

/// Everything the pusher keeps between pushes.
pub struct Pusher {
    hub: std::sync::Arc<HubClient>,
    device: Uuid,
    credential: Credential,
    store: TokenStore,
    backlog: Backlog,
    /// The GPUs, drives, batteries and inventory waiting to ride along with the next batch.
    pub(crate) browse: tokio::sync::watch::Sender<Option<daemon_core::wire::directory::Request>>,
    pub(crate) folders: tokio::sync::watch::Sender<Option<daemon_core::wire::FolderPolicy>>,
    announced: Announcements,
    containers: Option<ContainerUsageBatch>,
    inventory_deferred: bool,
    /// The agent usage waiting for the hub, a part of it in each batch.
    usage: UsageBacklog,
    /// Whether the hub named `grok` in its `threadPrograms` (K8 Section 8.2).
    keeps_grok: std::sync::Arc<std::sync::atomic::AtomicBool>,
    #[cfg(unix)]
    thread_summaries: thread_summaries::Pending,
    #[cfg(unix)]
    revised: revised::Lists,
    backoff: Backoff,
    /// The largest batch to try; smaller after `TOO_LARGE`.
    limit: usize,
    /// When a refused token is tried again; `Some` while pushing is stopped.
    stopped_until: Option<DateTime<Utc>>,
    renewal_tried: Option<DateTime<Utc>>,
    /// Where the spread of each retry wait comes from: a number from 0 to 1.
    spread: fn() -> f64,
    /// The operational key cache; `None` for a pusher that keeps none and sends no `keys`.
    keys: Option<Keeper>,
    /// The screen-sharing setup of krfb (K8 Section 11); `None` for a pusher that does none.
    #[cfg(target_os = "linux")]
    screen_sharing: Option<crate::screen_sharing::ScreenSharing>,
    /// A renewed token whose save waits for the person in the Keychain; not used until stored.
    unstored: Option<Unstored>,
    /// The daemon's folder, where [`MARK`](crate::keychain_wait::MARK) tells the app that a
    /// call of the Keychain waits.
    marks: Option<Home>,
    location: Option<location::Receiver>,
    estimate: anima_location::Estimate,
    /// Whether this pusher put the mark.
    marked: bool,
    /// The key of the device; `None` for a pusher that signs nothing.
    device_keys: Option<device_key::DeviceKeys>,
    /// The update of this daemon (K8 Section 8); `None` where only a person replaces it (ROL-044).
    #[cfg(target_os = "linux")]
    updates: Option<crate::update::fetch::Updates>,
    /// The setting "Keep awake" of this computer (K8 Section 15).
    keep_awake: crate::keep_awake::Exchange,
    /// How this machine replaces the program, from its distribution (R-897, AOS-030).
    updater: daemon_core::wire::Updater,
    /// The newest reports of the Anima OS image, in each batch of an `anima_os` daemon until a
    /// batch with them is `MALFORMED` (K8 Section 4, R-905, AOS-048).
    os_reports: batch::OsReports,
}

impl Pusher {
    #[must_use]
    pub fn new(hub: HubClient, device: Uuid, credential: Credential, store: TokenStore) -> Self {
        Self {
            hub: std::sync::Arc::new(hub),
            device,
            credential,
            store,
            backlog: Backlog::new(),
            browse: tokio::sync::watch::Sender::new(None),
            folders: tokio::sync::watch::Sender::new(None),
            announced: Announcements::default(),
            containers: None,
            inventory_deferred: false,
            usage: UsageBacklog::default(),
            keeps_grok: std::sync::Arc::default(),
            #[cfg(unix)]
            thread_summaries: thread_summaries::Pending::default(),
            #[cfg(unix)]
            revised: revised::Lists::default(),
            backoff: Backoff::default(),
            limit: BATCH_POINTS,
            stopped_until: None,
            renewal_tried: None,
            spread: pacing::os_spread,
            keys: None,
            #[cfg(target_os = "linux")]
            screen_sharing: None,
            unstored: None,
            marks: None,
            location: None,
            estimate: anima_location::Estimate::default(),
            marked: false,
            device_keys: None,
            #[cfg(target_os = "linux")]
            updates: None,
            keep_awake: crate::keep_awake::Exchange::default(),
            updater: daemon_core::wire::Updater::None,
            os_reports: batch::OsReports::default(),
        }
    }

    /// The same pusher with the operational key cache of `keeper`: each batch says what it
    /// holds, and each answer that names the keys updates it (K-E5 Section 2.1).
    #[must_use]
    pub fn with_keys(self, keeper: Keeper) -> Self {
        Self {
            keys: Some(keeper),
            ..self
        }
    }

    /// Takes what sampling produced.
    pub fn accept(&mut self, event: Event) {
        match event {
            Event::Point(point) => self.backlog.push(point),
            Event::Gpus(gpus) => self.announced.gpus = Some(gpus),
            Event::Storage(report) => self.announced.storage = Some(report),
            Event::Drives(drives) => self.announced.drives = Some(drives),
            Event::Batteries(batteries) => self.announced.batteries = Some(batteries),
            Event::NetworkInterfaces(found) => self.announced.network_interfaces = Some(found),
            Event::Inventory(inventory) => self.announced.inventory = Some(inventory),
            Event::Hardware(hardware) => self.announced.hardware = Some(hardware),
            Event::Containers(sample) => self.replace_containers(sample),
            Event::OsUpdate(report) => self.os_reports.update = report,
            Event::MachineCheck(report) => self.os_reports.checks = report,
            Event::Distribution(id) => self.announce_distribution(id),
            Event::AgentUsage(report) => self.usage.take(report),
            #[cfg(unix)]
            Event::ThreadSummaries(batch) => self.thread_summaries.replace(batch),
            #[cfg(unix)]
            Event::SessionReferences(list) => self.revised.session_references.replace(list),
            #[cfg(unix)]
            Event::SignIns(list) => self.revised.sign_ins.replace(list),
        }
    }

    /// Whether pushing is stopped for a refused token (K8 Section 6).
    #[must_use]
    pub const fn is_stopped(&self) -> bool {
        self.stopped_until.is_some()
    }

    /// One round at `now`: renew when due, drop stale points, then send batches oldest first
    /// until none is left or one fails. Returns how long to wait before the next round.
    pub async fn push_due(&mut self, now: DateTime<Utc>) -> Duration {
        if let Some(keys) = &mut self.keys {
            keys.tend(now).await;
        }
        if self.stopped_until.is_none() {
            self.renew_if_due(now).await;
        }
        let adopted = self.stopped_until.is_some() && self.adopt_changed_token().await;
        self.show_waits();
        if let Some(retry_at) = self.stopped_until
            && !adopted
            && now < retry_at
        {
            return RHYTHM;
        }
        #[cfg(unix)]
        self.ask_for_grok(now);
        loop {
            self.backlog.drop_stale(now);
            let waiting = self.backlog.batch().points().len();
            if waiting == 0 {
                return self.send_inventory(now).await;
            }
            match self.send(waiting.min(self.limit), now).await {
                Round::Sent => {}
                Round::Wait(wait) => return wait,
            }
        }
    }

    /// Sends one batch of at most `count` points and acts on the answer.
    async fn send(&mut self, count: usize, now: DateTime<Utc>) -> Round {
        let mut count = count;
        loop {
            let outgoing = self.backlog.batch().first(count);
            let Some(receipt) = outgoing.receipt() else {
                return Round::Sent;
            };
            let mut batch = self.batch(count);
            let deferred_inventory = inventory::defer(&mut batch);
            self.include_samples(&mut batch, now);
            self.inventory_deferred = deferred_inventory;
            let answer = if inventory::fits(&batch) {
                self.hub.push(&self.credential.token, &batch).await
            } else {
                Answer::Refused(RefusalCode::TooLarge)
            };
            match pacing::action(&answer) {
                Action::Remove => {
                    self.backlog.remove_through(receipt);
                    self.clear_announcements(deferred_inventory);
                    if batch.containers.is_some() {
                        self.containers = None;
                    }
                    self.usage.done();
                    self.limit = pacing::grown(count);
                    self.recovered();
                    self.update_accepted();
                    if let Answer::Accepted(Some(accepted)) = answer {
                        self.follow_accepted(&batch, accepted, now).await;
                    }
                    return Round::Sent;
                }
                Action::Drop(code) => {
                    report::batch_dropped(code, count);
                    self.backlog.remove_through(receipt);
                    // A refused list would ride along again and sink every later batch until
                    // the next discovery; the hub keeps the GPUs it has (K8 Section 4). Any
                    // MALFORMED clears the lists, so a correct one in a batch refused for its
                    // points also waits for the next discovery or change.
                    if batch.containers.is_some() || code == RefusalCode::Malformed {
                        self.containers = None;
                    }
                    if code == RefusalCode::Malformed {
                        self.forget_malformed(deferred_inventory);
                    }
                    return Round::Sent;
                }
                Action::Shrink => {
                    let Some(smaller) = pacing::smaller(count) else {
                        report::batch_dropped(RefusalCode::TooLarge, 1);
                        self.backlog.remove_through(receipt);
                        return Round::Sent;
                    };
                    self.limit = smaller;
                    count = smaller;
                }
                Action::Stop(code) => return Round::Wait(self.stop(code, now).await),
                Action::Wait => return Round::Wait(self.failed(&answer)),
            }
        }
    }

    fn failed<T>(&mut self, answer: &Answer<T>) -> Duration {
        if !self.backoff.is_failing() {
            match answer {
                Answer::Failed(cause) => report::push_failed(*cause),
                _ => report::hub_cannot_store(),
            }
        }
        self.backoff.failed((self.spread)())
    }

    fn recovered(&mut self) {
        if self.backoff.is_failing() {
            report::hub_back();
        }
        if self.stopped_until.take().is_some() {
            report::token_accepted_again();
        }
        self.backoff.recovered();
    }

    /// Stops pushing for 10 minutes. Logs only when it was pushing before (K8 Section 6). A
    /// refused token also deletes the whole key cache (R-147).
    async fn stop(&mut self, code: RefusalCode, now: DateTime<Utc>) -> Duration {
        if self.stopped_until.is_none() {
            report::token_refused(code);
        }
        if code == RefusalCode::TokenRefused
            && let Some(keys) = &mut self.keys
        {
            keys.forget().await;
        }
        let wait = TimeDelta::from_std(pacing::REFUSED_RETRY).unwrap_or(TimeDelta::minutes(10));
        self.stopped_until = Some(now + wait);
        RHYTHM
    }
}

enum Round {
    /// A batch left the buffer; the next goes at once.
    Sent,
    Wait(Duration),
}
