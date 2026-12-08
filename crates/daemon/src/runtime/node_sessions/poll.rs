//! The one long request for reads (K8 Section 13.2): the daemon listens on no port, so it asks
//! the hub for the reads of its sessions, answers each, and asks again at once; after a failure
//! it waits 5 seconds. The rhythm is pure ([`wait_after`]) and the loop takes its clock
//! ([`hold`]), so a test drives it with no real time.

use std::future::Future;
use std::path::PathBuf;
use std::time::Duration;

use daemon_core::wire::{MOST_SESSION_READS, RefusalCode, SessionRead};

use super::{reads, sharing};
use crate::config::home::Home;
use crate::hub::HubClient;
use crate::hub::answer::Answer;
use crate::runtime::HubTarget;

/// The wait after a request that failed (K8 Section 13.2).
pub(super) const RETRY: Duration = Duration::from_secs(5);

/// The wait before the token is read again while none can be used.
pub(super) const IDLE: Duration = Duration::from_secs(30);

/// The wait after the hub refused the token, as a refused push waits (K8 Section 6).
pub(super) const REFUSED: Duration = Duration::from_mins(10);

/// The longest one request may take: the hub holds it 25 seconds, and the answers to up to four
/// reads go on the same client.
const LONGEST: Duration = Duration::from_secs(35);

/// How one round ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Polled {
    /// The hub gave reads, and each got its answer.
    Answered,
    /// No read came while the hub held the request.
    Empty,
    /// No token can be used: no request.
    Idle,
    Failed,
    /// The hub refused the token or the device.
    Refused,
}

/// How long to wait after `polled` before the next round: none after an answer of the hub.
pub(super) const fn wait_after(polled: Polled) -> Option<Duration> {
    match polled {
        Polled::Answered | Polled::Empty => None,
        Polled::Idle => Some(IDLE),
        Polled::Failed => Some(RETRY),
        Polled::Refused => Some(REFUSED),
    }
}

/// Runs rounds until `round` gives `None`, waiting with `sleep` as [`wait_after`] says.
pub(super) async fn hold<R, F, S, W>(mut round: R, mut sleep: S)
where
    R: FnMut() -> F,
    F: Future<Output = Option<Polled>>,
    S: FnMut(Duration) -> W,
    W: Future<Output = ()>,
{
    while let Some(polled) = round().await {
        if let Some(wait) = wait_after(polled) {
            sleep(wait).await;
        }
    }
}

/// What one round needs: where the settings and the sessions are, the hub and the token.
pub(super) struct Reader {
    pub(super) home: Home,
    pub(super) user: PathBuf,
    pub(super) target: HubTarget,
    /// A client whose deadline outlasts the hold of the hub.
    pub(super) hub: HubClient,
}

impl Reader {
    /// One request for reads and the answer to each read it gave. The request is held also while
    /// the switch of OD-THR19 is off, so that each read gets `not_shared`, not `NODE_DOWN`
    /// (R-NEW-codev6g).
    pub(super) async fn round(&self) -> Polled {
        let Some(credential) = self.target.credential().await else {
            return Polled::Idle;
        };
        let reads = match self
            .hub
            .session_reads(&credential.token, self.target.device)
            .await
        {
            Answer::Accepted(Some(reads)) => reads.reads,
            Answer::Accepted(None) => return Polled::Empty,
            Answer::Refused(RefusalCode::TokenRefused | RefusalCode::WrongDevice) => {
                return Polled::Refused;
            }
            Answer::Refused(_) | Answer::Failed(_) => return Polled::Failed,
        };
        for read in reads.into_iter().take(MOST_SESSION_READS) {
            // The switch is read again for each read: it may have turned off while the hub held
            // the request.
            let Some(content) = self.answer(read).await else {
                return Polled::Failed;
            };
            // A lost answer ends the read at the hub as `NODE_DOWN`; nothing to retry here.
            let _ = self
                .hub
                .answer_session_read(&credential.token, &content)
                .await;
        }
        Polled::Answered
    }

    async fn answer(&self, read: SessionRead) -> Option<daemon_core::wire::SessionContent> {
        let (home, user, device) = (self.home.clone(), self.user.clone(), self.target.device);
        tokio::task::spawn_blocking(move || reads::answer_by(&sharing(&home), &user, device, &read))
            .await
            .ok()
    }
}

/// Holds the request for reads while the daemon runs; ends when the enrolment cannot be read.
pub(super) async fn run(home: Home, target: HubTarget, user: PathBuf) {
    let reading = home.clone();
    let Ok(Some(hub)) = tokio::task::spawn_blocking(move || client(&reading)).await else {
        tracing::warn!(
            "the reads of agent sessions cannot reach the hub; their content stays on this computer"
        );
        return;
    };
    let reader = Reader {
        home,
        user,
        target,
        hub,
    };
    hold(|| async { Some(reader.round().await) }, tokio::time::sleep).await;
}

fn client(home: &Home) -> Option<HubClient> {
    let config = home.read_config().ok()??;
    HubClient::reaching(config.hub.reach(), &home.link_socket(), LONGEST).ok()
}
