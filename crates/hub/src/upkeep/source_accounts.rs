//! The loops that read through the source accounts (SRC-021): the scheduler of the sources, the
//! followers of the sources of projects, the reader of the events of GitHub that start bots of
//! Code (THR-267), the runs of those bots (TH193) and the checkouts. They share one `Scheduling`,
//! so one budget and one pace.

use std::sync::Arc;

use anima_hub::{
    engine::sources,
    fleet::bots::{
        events::{EVENTS_EVERY, Watching, watch_events},
        runs::{self, RUNS_EVERY, Running, Starter},
    },
    schema::Dependencies,
    work::{
        checkout,
        projects::{self, LivePulls},
        workstreams::lead::waking::{WAKES_EVERY, Waking, wake_leads},
    },
};
use ring::rand::{SecureRandom as _, SystemRandom};
use tokio::task::JoinHandle;

/// 16 bytes from the random source of the OS, for the mark of a fence (TH198, finding 8); `None`
/// when the source fails, and then no run starts: no mark is made from a guess.
fn os_random() -> Option<[u8; 16]> {
    let mut bytes = [0; 16];
    SystemRandom::new().fill(&mut bytes).ok()?;
    Some(bytes)
}

/// The leads of the workstreams of this hub (WKS-012).
fn waking(dependencies: &Dependencies) -> Waking {
    Waking {
        db: dependencies.pool.clone(),
        bus: dependencies.bus.clone(),
        clock: dependencies.clock.clone(),
    }
}

/// The runs of the bots, with the facts of the nodes and the reads of GitHub of `scheduling`.
fn bot_runs(dependencies: &Dependencies, scheduling: sources::Scheduling) -> JoinHandle<()> {
    let running = Running {
        pool: dependencies.pool.clone(),
        bus: dependencies.bus.clone(),
        link: dependencies.runner.clone(),
        arrivals: dependencies.thread_arrivals.clone(),
        vault: dependencies.vault.clone(),
        forge: Arc::new(runs::Live { scheduling }),
        nodes: dependencies.bot_nodes.clone(),
        leads: Arc::new(waking(dependencies)),
        clock: dependencies.clock.clone(),
        random: os_random,
    };
    runs::start_runs(Starter::new(running), RUNS_EVERY)
}

/// Starts each loop that reads through the source accounts.
pub fn spawn(dependencies: &Dependencies) -> [JoinHandle<()>; 6] {
    let (pool, bus, clock) = (&dependencies.pool, &dependencies.bus, &dependencies.clock);
    let scheduling = sources::Scheduling::new(
        (pool.clone(), bus.clone(), clock.clone()),
        dependencies.vault.clone(),
        dependencies.sources.clone(),
    );
    [
        sources::spawn_scheduler(scheduling.clone()),
        projects::follow_sources(projects::Following {
            db: pool.clone(),
            bus: bus.clone(),
            clock: clock.clone(),
            vault: dependencies.vault.clone(),
            scheduling: scheduling.clone(),
        }),
        watch_events(
            Watching {
                scheduling: scheduling.clone(),
            },
            EVENTS_EVERY,
        ),
        bot_runs(dependencies, scheduling.clone()),
        wake_leads(
            waking(dependencies),
            Arc::new(LivePulls(scheduling.clone())),
            WAKES_EVERY,
        ),
        checkout::spawn(scheduling),
    ]
}
