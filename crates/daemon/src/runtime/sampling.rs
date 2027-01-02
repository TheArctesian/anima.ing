//! Inventory probing and telemetry sampling have independent clocks and task lifetimes.
#[cfg(target_os = "linux")]
pub(super) mod containers;
#[cfg(target_os = "linux")]
mod machine_check;
#[cfg(any(target_os = "linux", all(unix, test)))]
mod os_update;
use crate::{
    push::Event,
    readers::{self, Platform, Source, container::Container, gpu},
    sampling::{
        Sampler,
        batteries::BatteryWatch,
        drives::DriveWatch,
        gpu::Discovery,
        inventory::{InventoryWatch, Watch as Announced},
        network::NetworkWatch,
    },
};
use chrono::Utc;
use daemon_core::inventory::Inventory;
use std::{path::PathBuf, time::Duration};
use tokio::{
    sync::mpsc,
    time::{Instant, MissedTickBehavior, interval, interval_at},
};

/// The time between samplings (MET-014).
const SAMPLE_EVERY: Duration = Duration::from_secs(2);

/// The time between two probe runs of the tool inventory (CAP-027).
const PROBE_EVERY: Duration = Duration::from_mins(15);
const ACCESS_PROBE_EVERY: Duration = Duration::from_secs(30);

/// The time between two reads of the network interfaces (RA-075): a moved laptop or a new
/// address reaches the hub within a minute.
const NETWORK_EVERY: Duration = Duration::from_mins(1);
/// The readers of the Linux host that the daemon of a hosted hub does not run: the Docker cgroups
/// (R-820), and the status of the updater (R-905) and the checks (AOS-048) of Anima OS.
#[cfg(target_os = "linux")]
pub(super) fn host_readers(hosted: bool, events: &mpsc::Sender<Event>) -> tokio::task::JoinSet<()> {
    let mut tasks = tokio::task::JoinSet::new();
    if !hosted {
        tasks.spawn(containers::sample(events.clone()));
        tasks.spawn(os_update::send_reports(events.clone()));
        tasks.spawn(machine_check::send_reports(events.clone()));
    }
    tasks
}

pub(super) fn source(hosted_hub: Option<PathBuf>) -> Source {
    hosted_hub.map_or(Source::Machine(Platform::current()), |data| {
        let processors = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
        let processors = u64::try_from(processors).unwrap_or(1);
        Source::HostedHub(Container::new(PathBuf::from("/"), data, processors))
    })
}

pub(super) async fn sample(mut source: Source, events: mpsc::Sender<Event>) {
    let mac = matches!(source, Source::Machine(Platform::Macos));
    let gpus = source.has_gpus();
    let mut sampler = Sampler::new();
    let mut drives = DriveWatch::new();
    let mut batteries = BatteryWatch::new();
    let mut network = Network::of(&source);
    let mut watch = Watch::start(discover(mac, gpus, &events).await, Instant::now());
    let mut ticks = interval(SAMPLE_EVERY);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        ticks.tick().await;
        if watch.due(Instant::now()) {
            watch.replace(discover(mac, gpus, &events).await, Instant::now());
        }
        if let Some(changed) = network.due_change(Instant::now()).await
            && events
                .send(Event::NetworkInterfaces(changed))
                .await
                .is_err()
        {
            return;
        }
        let found = &watch.found;
        let now = Utc::now();
        let reading = source.reading(now, std::time::Instant::now()).await;
        if let Some(changed) = drives.changed(reading.drives.as_deref())
            && events.send(Event::Drives(changed)).await.is_err()
        {
            return;
        }
        if let Some(changed) = batteries.changed(reading.batteries.as_deref())
            && events.send(Event::Batteries(changed)).await.is_err()
        {
            return;
        }
        let gpus = found
            .placement
            .place_all(gpu::read(found.sources, mac, gpu::Caller::Sampling).await);
        if let Some(point) = sampler.take(now, reading, &gpus)
            && events.send(Event::Point(point)).await.is_err()
        {
            return;
        }
    }
}

pub(super) async fn probe(platform: Platform, events: mpsc::Sender<Event>) {
    let mut watch = InventoryWatch::new();
    let mut hardware = Announced::new();
    let mut distribution = Announced::new();
    let mut ticks = interval(PROBE_EVERY);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut access = interval_at(Instant::now() + ACCESS_PROBE_EVERY, ACCESS_PROBE_EVERY);
    access.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut last: Option<Inventory> = None;
    loop {
        let full = tokio::select! {
            _ = ticks.tick() => true,
            _ = access.tick(), if last.as_ref().is_some_and(|read| read.remote_access.is_some()) => false,
        };
        if full
            && let Some(changed) = distribution.changed(
                readers::distribution(platform).await,
                std::time::Instant::now(),
            )
            && events
                .send(Event::Distribution(changed.clone()))
                .await
                .is_err()
        {
            return;
        }
        let read = refresh_inventory(platform, full, &mut last).await;
        if let Some(changed) = watch.changed(read, std::time::Instant::now())
            && events.send(Event::Inventory(changed)).await.is_err()
        {
            return;
        }
        if full
            && let Some(changed) =
                hardware.changed(readers::hardware(platform).await, std::time::Instant::now())
            && events.send(Event::Hardware(changed.clone())).await.is_err()
        {
            return;
        }
    }
}

async fn refresh_inventory(
    platform: Platform,
    full: bool,
    last: &mut Option<Inventory>,
) -> Option<Inventory> {
    if full {
        let read = readers::inventory(platform).await;
        if let Some(found) = &read {
            *last = Some(found.clone());
        }
        read
    } else {
        if let Some(found) = last {
            readers::refresh_remote_access(found).await;
        }
        last.clone()
    }
}

/// The read of the network interfaces of the machine, each [`NETWORK_EVERY`]; never in the
/// container of a hosted hub, whose interfaces are the server's (HMD-074).
struct Network {
    platform: Option<Platform>,
    watch: NetworkWatch,
    next: Instant,
}

impl Network {
    fn of(source: &Source) -> Self {
        let platform = match source {
            Source::Machine(platform) => Some(*platform),
            Source::HostedHub(_) => None,
        };
        Self {
            platform,
            watch: NetworkWatch::new(),
            next: Instant::now(),
        }
    }

    async fn due_change(&mut self, now: Instant) -> Option<Vec<daemon_core::wire::BatchInterface>> {
        let platform = self.platform?;
        if now < self.next {
            return None;
        }
        self.next = now + NETWORK_EVERY;
        let read = readers::network(platform).await;
        self.watch.changed(read, now.into_std())
    }
}

struct Watch {
    found: Discovery,
    next: Instant,
}

impl Watch {
    fn start(found: Discovery, now: Instant) -> Self {
        let next = found.next_at(now, None);
        Self { found, next }
    }

    fn due(&self, now: Instant) -> bool {
        now >= self.next
    }

    fn replace(&mut self, again: Discovery, now: Instant) {
        self.next = again.next_at(now, Some(&self.found));
        self.found = again;
    }
}

/// Tells the pusher the whole set, `[]` included (K8 Section 4).
async fn discover(mac: bool, look: bool, events: &mpsc::Sender<Event>) -> Discovery {
    let read = if look {
        gpu::read(gpu::Sources::ALL, mac, gpu::Caller::Sampling).await
    } else {
        Vec::new()
    };
    let found = Discovery::new(read);
    events.send(Event::Gpus(found.announce.clone())).await.ok();
    found
}

#[cfg(all(test, target_os = "linux"))]
mod tests;
