//! The routes of applications in the hub process (task H21): the socket of the one interface of
//! the route proxy, served only when `ANIMA_ROUTES_SOCKET` is set (off by default, SF-329), and
//! the round that reads the proof of each name and orders its certificate. The issuer stays
//! "not configured" until the operator gives an ACME account (OD-HOST-44). I/O edge: the logs
//! hold counts and fault words only (LOG-007).

use std::{sync::Arc, time::Duration};

use anima_hub::{
    clock::Clock,
    config::Config,
    fleet::credentials::Vault,
    schema::Dependencies,
    work::routes::{self, Ordering, Settings, SystemDns, certificates::NotConfigured},
};
use sqlx::PgPool;
use tokio::{task::JoinHandle, time::MissedTickBehavior};

/// The time between two rounds. A proven name is lost only after three failed reads in a row
/// (SF-234), so a name that stops resolving to the hub stops serving within half an hour.
const ROUND_EVERY: Duration = Duration::from_mins(10);

/// Starts the round and, when it is on, the socket of the proxy.
pub fn spawn(dependencies: &Dependencies) -> Vec<JoinHandle<()>> {
    let round = Rounds {
        db: dependencies.pool.clone(),
        vault: dependencies.vault.clone(),
        clock: dependencies.clock.clone(),
        settings: Settings::new(&dependencies.config, dependencies.policy.clone()),
    };
    let mut jobs = vec![tokio::spawn(round.keep())];
    jobs.extend(socket(dependencies));
    jobs
}

struct Rounds {
    db: PgPool,
    vault: Vault,
    clock: Arc<dyn Clock>,
    settings: Settings,
}

impl Rounds {
    async fn keep(self) {
        let Ok(dns) = SystemDns::new() else {
            job_failed("dns");
            return;
        };
        let mut ticks = tokio::time::interval(ROUND_EVERY);
        ticks.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            ticks.tick().await;
            let ordering = Ordering {
                db: &self.db,
                vault: &self.vault,
                resolver: &dns,
                issuer: &NotConfigured,
            };
            match routes::round(ordering, &self.settings, self.clock.now()).await {
                Ok(done) => tracing::debug!(
                    job = "routes",
                    checked = done.checked,
                    proven = done.proven,
                    unread = done.unread,
                    stored = done.renewed.stored,
                    failed = done.renewed.failed,
                    warned = done.warned,
                    "round of the routes"
                ),
                Err(error) => job_failed(fault(&error)),
            }
        }
    }
}

/// The fault word of a failed round; never its text (LOG-007).
const fn fault(error: &routes::Error) -> &'static str {
    match error {
        routes::Error::Database(_) => "database",
        routes::Error::Seal(_) => "seal",
        routes::Error::Notifications(_) => "notifications",
        _ => "routes",
    }
}

fn job_failed(fault: &'static str) {
    tracing::warn!(job = "routes", fault, "scheduled job failed");
}

/// Serves the socket of the proxy when `ANIMA_ROUTES_SOCKET` is set. The configuration refuses a
/// socket with no user ID of the proxy (SF-329).
#[cfg(unix)]
fn socket(dependencies: &Dependencies) -> Option<JoinHandle<()>> {
    use routes::door;

    let config: &Config = &dependencies.config;
    let (path, proxy_uid) = (config.routes.socket.as_ref()?, config.routes.proxy_uid?);
    let listener = door::bind(path)
        .inspect_err(|error| {
            let kind = error.kind();
            tracing::warn!(job = "routes", fault = "socket", ?kind, "no route serves");
        })
        .ok()?;
    let door = door_of(dependencies, proxy_uid);
    Some(tokio::spawn(door::serve(listener, Arc::new(door))))
}

/// What the interface of the proxy needs, from the hub's own parts.
#[cfg(unix)]
fn door_of(dependencies: &Dependencies, proxy_uid: u32) -> routes::door::Door {
    use routes::door::{DeviceStreams, Door, IDLE_DEFAULT, Network};

    Door {
        db: dependencies.pool.clone(),
        vault: dependencies.vault.clone(),
        clock: dependencies.clock.clone(),
        connector: Arc::new(Network(dependencies.policy.clone())),
        streams: DeviceStreams::new(dependencies.config.routes.streams_per_device),
        proxy_uid,
        idle: IDLE_DEFAULT,
    }
}

/// Routing needs a hub on Linux (R-366): no socket here.
#[cfg(not(unix))]
fn socket(dependencies: &Dependencies) -> Option<JoinHandle<()>> {
    if dependencies.config.routes.socket.is_some() {
        tracing::warn!(
            job = "routes",
            fault = "platform",
            "Routing needs a hub on Linux."
        );
    }
    None
}
