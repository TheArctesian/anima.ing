//! The routes of applications in the hub process (tasks H21 and H22): the socket of the one
//! interface of the route proxy, served only when `ANIMA_ROUTES_SOCKET` is set (off by default,
//! SF-329), and the round that reads the proof of each name and orders its certificate. The
//! issuer is the ACME flow with the challenge `DNS-01` at Cloudflare when
//! `ANIMA_ROUTES_CLOUDFLARE_TOKEN_FILE` is set, and "not configured" otherwise. The token is read
//! from its file once, here, at start (SEC-004). I/O edge: the logs hold counts and fault words
//! only, never the token or a path of a secret (LOG-007).

use std::{sync::Arc, time::Duration};

use anima_hub::{
    clock::Clock,
    config::Certificates,
    config::Config,
    fleet::credentials::Secret,
    fleet::credentials::Vault,
    schema::Dependencies,
    work::routes::{
        self, Ordering, Settings, SystemDns,
        certificates::{
            Issuer, NotConfigured,
            acme::{Acme, ChallengeZone, Waits},
            authority::HttpAuthority,
            cloudflare::Cloudflare,
            dns01::Placement,
            removals::StoredRemovals,
        },
    },
};
use reqwest::Url;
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
        issuer: issuer(dependencies),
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
    issuer: Box<dyn Issuer>,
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
                issuer: self.issuer.as_ref(),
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

/// The issuer of the hub: the ACME flow when the certificates are configured and their token
/// file reads, and "not configured" otherwise.
fn issuer(dependencies: &Dependencies) -> Box<dyn Issuer> {
    let built = (dependencies.config.routes.certificates.as_ref())
        .map(|settings| acme(dependencies, settings));
    let (issuer, kind): (Box<dyn Issuer>, &str) = match built {
        Some(Ok(issuer)) => (issuer, "acme dns-01"),
        Some(Err(fault)) => {
            job_failed(fault);
            (Box::new(NotConfigured), "not configured")
        }
        None => (Box::new(NotConfigured), "not configured"),
    };
    tracing::info!(job = "routes", issuer = kind, "certificates");
    issuer
}

/// The ACME flow of the settings, or the fault word of the step that failed.
fn acme(
    dependencies: &Dependencies,
    settings: &Certificates,
) -> Result<Box<dyn Issuer>, &'static str> {
    let token = std::fs::read(&settings.token_file)
        .map(Secret::new)
        .map_err(|_| "certificates token file")?;
    let zone = (settings.zone_id.as_str(), settings.zone.as_str());
    let zone = Cloudflare::new(zone, &token, dependencies.policy.clone())
        .map_err(|_| "certificates zone")?;
    drop(token);
    let directory = Url::parse(&settings.directory).map_err(|_| "certificates directory")?;
    let keeping = (dependencies.pool.clone(), dependencies.vault.clone());
    let clock = dependencies.clock.clone();
    let authority = HttpAuthority::new(directory, keeping, clock, dependencies.policy.clone());
    let resolver = SystemDns::new().map_err(|_| "dns")?;
    let challenges = ChallengeZone {
        zone: Box::new(zone),
        placement: if settings.delegated {
            Placement::Delegated
        } else {
            Placement::InZone
        },
        removals: Box::new(StoredRemovals {
            db: dependencies.pool.clone(),
            zone: settings.zone.clone(),
        }),
    };
    let flow = Acme::new(authority, challenges, Box::new(resolver), Waits::HUB);
    Ok(Box::new(flow))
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
