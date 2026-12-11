//! The socket of the channel (K12 Sections 4.1 to 4.3). The hub makes it with mode `0660` in the
//! folder of the volume `runner_socket`, which gives it the group of the runner. At `accept` the
//! kernel names the peer: a peer that is not `ANIMA_RUNNER_UID` is closed with no byte sent. At
//! most two connections prove themselves at one time, each within [`Timing::handshake`]. After a
//! refusal the hub writes the event `runner.refused` and waits [`Timing::refused_pause`] before
//! the next accept. An admitted runner ends the channel before it.

use std::{
    fs, io,
    os::unix::fs::{FileTypeExt as _, PermissionsExt as _},
    path::Path,
    sync::Arc,
};

use anima_runner_channel::{
    PROTOCOL,
    handshake::{self, Refusal},
    message::Version,
    proof::Token,
};
use async_trait::async_trait;
use sqlx::PgPool;
use tokio::{
    net::{UnixListener, UnixStream},
    sync::{Semaphore, mpsc, oneshot},
    time::timeout,
};

use super::{Link, Timing, session};
use crate::{
    clock::Clock,
    fleet::events::{self, ActorKind, Bus, NewEvent, Severity, Source},
};

/// The connections that may prove themselves at one time (K12 Section 4.3).
const PROVING: usize = 2;
/// The wait after a failed accept, so the loop does not spin.
const ACCEPT_PAUSE: std::time::Duration = std::time::Duration::from_millis(100);

/// Where a refused connection is written: the event log of the hub, or a double in tests.
#[async_trait]
pub trait Refusals: Send + Sync {
    /// `runner` is the version that the runner sent, when it sent one.
    async fn refused(&self, refusal: &Refusal, runner: Option<&Version>);
}

/// What the socket needs.
pub struct Listening {
    pub link: Link,
    pub token: Token,
    /// The one user that may connect (`ANIMA_RUNNER_UID`, 10003).
    pub runner_uid: u32,
    pub hub_version: Version,
    pub timing: Timing,
    pub clock: Arc<dyn Clock>,
    pub refusals: Arc<dyn Refusals>,
}

/// Makes the socket at `path` with mode `0660`. A socket an earlier hub left there is replaced;
/// any other file is refused.
///
/// # Errors
/// `path` holds a file that is not a socket, or the socket cannot be made.
pub fn bind(path: &Path) -> io::Result<UnixListener> {
    match fs::symlink_metadata(path) {
        Ok(left) if left.file_type().is_socket() => fs::remove_file(path)?,
        Ok(_) => return Err(io::ErrorKind::AlreadyExists.into()),
        Err(_) => {}
    }
    let listener = UnixListener::bind(path)?;
    if let Err(error) = fs::set_permissions(path, fs::Permissions::from_mode(0o660)) {
        let _ = fs::remove_file(path);
        return Err(error);
    }
    Ok(listener)
}

/// What the proof of one connection gave.
enum Proven {
    Admitted(UnixStream, Version),
    Refused,
}

/// Proves one connection within the time of K12 and records a refusal.
async fn prove(mut stream: UnixStream, listening: Arc<Listening>) -> Proven {
    let proof = handshake::admit(&mut stream, &listening.token, &listening.hub_version);
    let refusal = match timeout(listening.timing.handshake, proof).await {
        Ok(Ok(version)) => return Proven::Admitted(stream, version),
        Ok(Err(refusal)) => refusal,
        Err(_) => Refusal::Malformed,
    };
    drop(stream);
    let version = match &refusal {
        Refusal::Protocol { version, .. } => {
            listening
                .link
                .mismatched(version.clone(), listening.clock.now());
            Some(version)
        }
        _ => None,
    };
    listening.refusals.refused(&refusal, version).await;
    Proven::Refused
}

/// Serves the socket until the task is stopped; the channel of an admitted runner ends with it.
pub async fn serve(listener: UnixListener, listening: Arc<Listening>) {
    let proving = Arc::new(Semaphore::new(PROVING));
    let (proven_tx, mut proven) = mpsc::channel::<Proven>(PROVING);
    let mut current: Option<oneshot::Sender<()>> = None;
    loop {
        tokio::select! {
            accepted = listener.accept() => {
                let Ok((stream, _)) = accepted else {
                    tokio::time::sleep(ACCEPT_PAUSE).await;
                    continue;
                };
                if !stream.peer_cred().is_ok_and(|peer| peer.uid() == listening.runner_uid) {
                    drop(stream);
                    listening.refusals.refused(&Refusal::Peer, None).await;
                    tokio::time::sleep(listening.timing.refused_pause).await;
                    continue;
                }
                let Ok(permit) = Arc::clone(&proving).try_acquire_owned() else {
                    continue;
                };
                let (listening, proven_tx) = (Arc::clone(&listening), proven_tx.clone());
                tokio::spawn(async move {
                    let _ = proven_tx.send(prove(stream, listening).await).await;
                    drop(permit);
                });
            }
            Some(outcome) = proven.recv() => match outcome {
                // The channel before ends when its sender drops (K12 Section 4.3).
                Proven::Admitted(stream, version) => {
                    drop(current.replace(admit(&listening, stream, version)));
                }
                Proven::Refused => tokio::time::sleep(listening.timing.refused_pause).await,
            },
        }
    }
}

/// Starts the channel of an admitted runner; the sender ends it when it is dropped.
fn admit(listening: &Listening, stream: UnixStream, version: Version) -> oneshot::Sender<()> {
    let (replace, replaced) = oneshot::channel();
    listening.link.admitted(version, listening.clock.now());
    let (link, timing, clock) = (
        listening.link.clone(),
        listening.timing,
        Arc::clone(&listening.clock),
    );
    tokio::spawn(async move {
        let ending = session::serve(stream, link, (timing, clock), replaced).await;
        tracing::info!(
            job = "runner",
            ending = ending.word(),
            "the channel to the runner ended"
        );
    });
    replace
}

/// The event log of the hub as the place of refusals: `runner.refused` with its cause and the two
/// versions (Section 6.15.3 of agent-threads.md). Never a proof or a byte of a frame.
pub struct EventLog {
    pub db: PgPool,
    pub bus: Bus,
    pub clock: Arc<dyn Clock>,
    pub hub_version: Version,
}

/// The text of the event: fixed words, the cause, and the versions.
#[must_use]
pub fn refusal_message(refusal: &Refusal, runner: Option<&Version>, hub: &Version) -> String {
    let cause = refusal.cause();
    match (refusal, runner) {
        (Refusal::Protocol { protocol, .. }, Some(runner)) => format!(
            "runner.refused: {cause} (runner {} protocol {protocol}, hub {} protocol {PROTOCOL})",
            runner.as_str(),
            hub.as_str()
        ),
        _ => format!("runner.refused: {cause} (hub {})", hub.as_str()),
    }
}

#[async_trait]
impl Refusals for EventLog {
    async fn refused(&self, refusal: &Refusal, runner: Option<&Version>) {
        let event = NewEvent {
            severity: Severity::Warning,
            source: Source::Hub,
            device: None,
            message: refusal_message(refusal, runner, &self.hub_version),
            actor: ActorKind::Hub,
        };
        let now = self.clock.now();
        let written = match self.db.acquire().await {
            Ok(mut conn) => events::record(&mut conn, &self.bus, now, event)
                .await
                .is_ok(),
            Err(_) => false,
        };
        if !written {
            let cause = refusal.cause();
            tracing::warn!(
                job = "runner",
                fault = "event",
                cause,
                "a refusal was not recorded"
            );
        }
    }
}
