//! One journalled simulator lease attempt on the enrolled daemon's K10 route.

mod journal;
mod platforms;
mod run;
mod screens;

use std::{sync::Arc, time::Duration};

use chrono::Utc;

use daemon_core::wire::{
    AndroidEmulatorOffers, Claim, Free, Held, Switch, WorkArchitecture, WorkKind, WorkOs, WorkType,
};
use serde_json::Value;
use tokio::sync::Mutex;
use tokio::task::JoinSet;

use super::HubTarget;
use crate::{
    config::{home::Home, origin::Reach, private_file},
    hub::answer::Answer,
    token_store::Credential,
};
use journal::{Journal, Work};
use platforms::Adapters;

const TYPES: [WorkType; 2] = [WorkType::DevicePrepare, WorkType::DeviceReclaim];
const RECHECK: Duration = Duration::from_mins(15);
const RECHECK_OFFERS: Duration = Duration::from_secs(45);

pub(super) fn begin(
    home: &Home,
    target: HubTarget,
    local_phone_selection: bool,
) -> tokio::task::JoinHandle<()> {
    tokio::spawn(run(home.clone(), target, local_phone_selection))
}

async fn run(home: Home, target: HubTarget, local_phone_selection: bool) {
    let select_phone = async {
        if local_phone_selection {
            super::phone_selection::run(home.clone(), target.clone()).await;
        }
    };
    tokio::join!(run_leases(&home, &target), select_phone);
}

async fn run_leases(home: &Home, target: &HubTarget) {
    if target.device.is_nil()
        || matches!(target.origin.reach(), Reach::OwnLinkSocket)
        || !private_file::running_user().is_ok_and(|user| user != 0)
    {
        return;
    }
    let Some(mut worker) = Worker::open(home, target).await else {
        return;
    };
    let mut cadence = tokio::time::interval(Duration::from_secs(11));
    cadence.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        cadence.tick().await;
        worker.tick(target);
        worker.refresh().await;
        worker.refresh_android_offers().await;
        worker.screens.refresh(target, &worker.store);
        if let Some(claim) = worker.claim(target)
            && let Some(credentials) = credential(target).await
            && let Answer::Accepted(Some(item)) =
                target.hub.claim_work(&credentials.token, &claim).await
        {
            worker.submit(target, item);
        }
    }
}

async fn credential(target: &HubTarget) -> Option<Credential> {
    let tokens = target.tokens.clone();
    let credentials = tokio::task::spawn_blocking(move || tokens.load())
        .await
        .ok()?
        .ok()??;
    (credentials.hub == target.origin && credentials.expires_at > Utc::now()).then_some(credentials)
}

struct Worker {
    journal: Journal,
    store: Arc<Mutex<Adapters>>,
    waiting: Option<Work>,
    working: Option<Held>,
    tasks: JoinSet<run::Next>,
    screens: screens::Screens,
    usable: bool,
    can_prepare: bool,
    next_inventory: tokio::time::Instant,
    next_android_offers: tokio::time::Instant,
    android_offers: Option<AndroidEmulatorOffers>,
}

impl Worker {
    async fn open(home: &Home, target: &HubTarget) -> Option<Self> {
        let journal = Journal::open(home, target);
        let waiting = journal.load().ok()?;
        let store = Adapters::open(home).await?;
        let can_prepare = store.can_prepare().await;
        Some(Self {
            journal,
            store: Arc::new(Mutex::new(store)),
            waiting,
            working: None,
            tasks: JoinSet::new(),
            screens: screens::Screens::default(),
            usable: true,
            can_prepare,
            next_inventory: tokio::time::Instant::now() + RECHECK,
            next_android_offers: tokio::time::Instant::now(),
            android_offers: None,
        })
    }

    async fn refresh(&mut self) {
        if let Ok(store) = self.store.try_lock()
            && store.blocked_prepares()
        {
            self.can_prepare = false;
        }

        if self.usable
            && self.held().is_none()
            && tokio::time::Instant::now() >= self.next_inventory
            && let Ok(mut store) = self.store.try_lock()
        {
            store.resume_cleanup().await;
            self.can_prepare = store.can_prepare().await;
            self.next_inventory = tokio::time::Instant::now() + RECHECK;
        }
    }

    async fn refresh_android_offers(&mut self) {
        if !cfg!(target_os = "linux")
            || !self.usable
            || self.held().is_some()
            || tokio::time::Instant::now() < self.next_android_offers
        {
            return;
        }
        if let Ok(store) = self.store.try_lock() {
            self.android_offers = store.android_offers().await;
            self.can_prepare = self
                .android_offers
                .as_ref()
                .is_some_and(|offers| !offers.as_slice().is_empty());
            self.next_android_offers = tokio::time::Instant::now() + RECHECK_OFFERS;
        }
    }

    fn supported(&self) -> &[WorkType] {
        if !self.usable {
            &[]
        } else if self.can_prepare {
            &TYPES
        } else {
            &TYPES[1..]
        }
    }

    fn claim(&self, target: &HubTarget) -> Option<Claim> {
        let types = self.supported();
        if types.is_empty() {
            return None;
        }
        let architecture = match std::env::consts::ARCH {
            "aarch64" => WorkArchitecture::Aarch64,
            "x86_64" => WorkArchitecture::X86_64,
            _ => return None,
        };
        Some(Claim {
            android_emulator_offers: (self.can_prepare
                && self.held().is_none()
                && tokio::time::Instant::now() < self.next_android_offers)
                .then(|| self.android_offers.clone())
                .flatten(),
            build_recipes: None,
            device: target.device,
            switch: Switch::Off,
            applications: Switch::Off,
            types: types.to_vec(),
            kinds: vec![WorkKind::Host],
            os: work_os(),
            architecture,
            free: Free {
                slots: 0,
                memory_bytes: 0,
                disk_bytes: 0,
            },
            holds: self.held().into_iter().collect(),
            unclean: false,
        })
    }

    fn held(&self) -> Option<Held> {
        self.working
            .or_else(|| self.waiting.as_ref().map(Work::held))
    }

    fn tick(&mut self, target: &HubTarget) {
        if let Some(result) = self.tasks.try_join_next() {
            self.working = None;
            match result {
                Ok(run::Next::Replay(work)) => self.waiting = Some(work),
                Ok(run::Next::Complete) => {}
                Err(_) => self.usable = false,
            }
        }
        if self.usable
            && self.working.is_none()
            && let Some(work) = self.waiting.take()
        {
            self.working = Some(work.held());
            self.tasks.spawn(run::deliver(
                self.store.clone(),
                self.journal.clone(),
                target.clone(),
                work,
            ));
        }
    }

    fn submit(&mut self, target: &HubTarget, item: Value) {
        if !self.usable || self.held().is_some() {
            return;
        }
        let Some(work) = Work::claimed(item) else {
            return;
        };
        if !self.supported().contains(&work.kind) {
            return;
        }
        if self.journal.save(Some(&work)).is_err() {
            self.usable = false;
            return;
        }
        if let Some(reclaim @ daemon_core::wire::DeviceParameters::Reclaim(_)) = work.parameters() {
            self.screens.reclaim(reclaim.scope());
        }
        self.waiting = Some(work);
        self.tick(target);
    }
}

const fn work_os() -> WorkOs {
    #[cfg(target_os = "macos")]
    {
        WorkOs::Macos
    }
    #[cfg(target_os = "linux")]
    {
        WorkOs::Linux
    }
}
