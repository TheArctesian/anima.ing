//! The loops that read through the source accounts (SRC-021): the scheduler of the sources, the
//! followers of the sources of projects, the reader of the events of GitHub that start bots of
//! Code (THR-267) and the checkouts. They share one `Scheduling`, so one budget and one pace.

use anima_hub::{
    engine::sources,
    fleet::bots::events::{EVENTS_EVERY, Watching, watch_events},
    schema::Dependencies,
    work::{checkout, projects},
};
use tokio::task::JoinHandle;

/// Starts each loop that reads through the source accounts.
pub fn spawn(dependencies: &Dependencies) -> [JoinHandle<()>; 4] {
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
        checkout::spawn(scheduling),
    ]
}
