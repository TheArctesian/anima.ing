//! The supervisor of the runner (K12 Sections 4 and 7): it dials the hub, serves each channel,
//! dials again after 1 second doubled up to 30 seconds, stops the runs that lived 600 seconds with
//! no channel (`orphan`), and at a stop of the container stops each run with the cause `update`.

mod backoff;
mod dial;
pub mod life;
pub mod login;
pub mod runs;
pub mod session;

use std::{
    net::SocketAddr,
    path::PathBuf,
    sync::{Arc, PoisonError},
    time::Duration,
};

use anima_runner_channel::{
    PROTOCOL,
    handshake::Distrust,
    message::{
        Egress, ProgramVersion, Version,
        from_hub::Install,
        from_runner::{FromRunner, Ready},
    },
    proof::Token,
};
use async_trait::async_trait;
use tokio::{
    sync::{mpsc, watch},
    time::{Instant, sleep},
};

pub use self::{
    backoff::{Backoff, Orphan},
    dial::{DialError, dial},
    life::{Drive, Life, Vendor},
    login::Logins,
    runs::{Runs, Surroundings},
    session::Close,
};
use crate::{
    egress,
    install::{self, Installer},
    limits,
};

/// What the runner measures of its surroundings before each `ready`.
#[async_trait]
pub trait Survey: Send + Sync {
    async fn survey(&self) -> Surroundings;
}

/// The survey of the host: the egress probe and the figures of the control group.
pub struct Host {
    pub volume: PathBuf,
    pub probes: Vec<SocketAddr>,
}

#[async_trait]
impl Survey for Host {
    async fn survey(&self) -> Surroundings {
        let routes = std::fs::read_to_string("/proc/net/route").unwrap_or_default();
        let targets = egress::targets(egress::default_gateway(&routes), &self.probes);
        let egress = egress::probe(&targets, egress::WAIT).await;
        Surroundings {
            egress,
            limits: limits::read(&self.volume)
                .ok()
                .filter(anima_runner_channel::message::Limits::plausible),
        }
    }
}

/// What a channel needs of the supervisor.
pub struct Context {
    pub life: Arc<Life>,
    pub survey: Arc<dyn Survey>,
    pub installer: Arc<Installer>,
    /// The queue of [`install::serve`]: one install at a time.
    pub installs: mpsc::Sender<Install>,
    /// The sign-ins of the hub itself (K12 Section 8.4).
    pub logins: Arc<Logins>,
    pub version: Version,
    pub data: PathBuf,
}

impl Context {
    /// The frame `ready` (K12 Section 5.3).
    #[must_use]
    pub fn ready(&self, surroundings: Surroundings) -> FromRunner {
        let record = self
            .life
            .record
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let entries = |installed: bool| {
            self.installer
                .catalogue
                .iter()
                .filter_map(move |recipe| {
                    let plan = install::plan(*recipe, &self.installer.programs)?;
                    if installed && std::fs::symlink_metadata(&plan.binary).is_err() {
                        return None;
                    }
                    Some(ProgramVersion {
                        program: recipe.program,
                        version: Version::new(recipe.version)?,
                    })
                })
                .collect()
        };
        FromRunner::Ready(Box::new(Ready {
            protocol: PROTOCOL,
            runner_version: self.version.clone(),
            catalogue: entries(false),
            installed: entries(true),
            slots: record.open_slots(),
            persistent_workspaces: life::saved::available(),
            limits: surroundings.limits,
            egress: surroundings.egress,
            runs: record.listed(),
        }))
    }
}

/// Starts [`install::serve`] for `installer`, with its reports on `outbound`; the install task
/// ends when each sender of the queue that it gives is dropped.
#[must_use]
pub fn installing(
    installer: &Arc<Installer>,
    outbound: mpsc::Sender<FromRunner>,
) -> mpsc::Sender<Install> {
    let (installs, requests) = mpsc::channel(install::QUEUE);
    tokio::spawn(install::serve(Arc::clone(installer), requests, outbound));
    installs
}

/// The dial of the supervisor: the socket of the hub, the user of the hub and the token.
pub struct Hub {
    pub socket: PathBuf,
    pub user: u32,
    pub token: Token,
}

pub(crate) fn stop_all(context: &Context, word: &str) {
    let mut record = context
        .life
        .record
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    for run in record.all() {
        record.stop(run, life::code(word));
    }
}

/// The dial between two channels: the hub, the wait before the next dial and the orphan time.
struct Dialer {
    hub: Hub,
    backoff: Backoff,
    orphan: Orphan,
}

impl Dialer {
    /// Dials once and serves the channel that it gives; the wait before the next dial, or `None`
    /// when the channel ended for a shutdown.
    async fn attempt(
        &mut self,
        context: &Context,
        queues: session::Queues<'_>,
    ) -> Option<Duration> {
        let hub = &self.hub;
        match dial(&hub.socket, hub.user, &hub.token, &context.version).await {
            Ok((stream, _)) => {
                self.backoff.reset();
                self.orphan.joined();
                let close = session::serve(stream, context, queues).await;
                self.orphan.lost(Instant::now());
                log_closed(close);
                (close != Close::Shutdown).then(|| self.backoff.wait())
            }
            Err(error) => {
                log_dial(&error);
                Some(if matches!(error, DialError::Distrust(Distrust::Proof)) {
                    backoff::DISTRUST
                } else {
                    self.backoff.wait()
                })
            }
        }
    }
}

/// The log line of a closed channel: its cause only.
fn log_closed(close: Close) {
    tracing::info!(close = ?close, "runner.channel.closed");
}

/// The log line of a dial that failed: a refused proof, or the error, which holds no secret.
fn log_dial(error: &DialError) {
    if matches!(error, DialError::Distrust(Distrust::Proof)) {
        log_refused();
    } else {
        log_failed(error);
    }
}

fn log_refused() {
    tracing::warn!(cause = "proof", "runner.hub.refused");
}

fn log_failed(error: &DialError) {
    tracing::warn!(%error, "runner.dial.failed");
}

/// Dials the hub and serves each channel until `shutdown`.
pub async fn supervise(
    hub: Hub,
    context: Context,
    mut outbound: mpsc::Receiver<FromRunner>,
    mut shutdown: watch::Receiver<bool>,
) {
    let mut dialer = Dialer {
        hub,
        backoff: Backoff::default(),
        orphan: Orphan::default(),
    };
    dialer.orphan.lost(Instant::now());
    loop {
        let queues = session::Queues {
            outbound: &mut outbound,
            shutdown: &mut shutdown,
        };
        let Some(wait) = dialer.attempt(&context, queues).await else {
            return;
        };
        if dialer.orphan.expired(Instant::now()) {
            stop_all(&context, "orphan");
        }
        tokio::select! {
            () = sleep(wait) => {}
            _ = shutdown.changed() => {
                stop_all(&context, "update");
                return;
            }
        }
    }
}

/// An egress that the tests set.
pub struct Fixed(pub Surroundings);

#[async_trait]
impl Survey for Fixed {
    async fn survey(&self) -> Surroundings {
        self.0
    }
}

/// The egress before the first survey.
pub const UNKNOWN: Surroundings = Surroundings {
    egress: Egress::Unknown,
    limits: None,
};
