//! The copy of a sign-in while the daemon runs (K8 Sections 14.2 to 14.4, TH206): the report of
//! the sign-in states in the batches, and the long request that waits for a copy that the person
//! asks for. The long request is held only while the switch at the machine permits a program, and
//! the switch is read again for each request, so a `deny` applies at once. The rhythm is pure
//! ([`wait_after`], [`status_due`]); the loops end when the daemon aborts their tasks.

use std::path::PathBuf;
use std::time::Duration;

use daemon_core::wire::{
    RefusalCode, SignInCopy, SignInCopyState, SignInReport, SignInRequest, SignInState, SignIns,
};
use tokio::sync::mpsc;
use tokio::task::JoinSet;
use uuid::Uuid;

use super::HubTarget;
use super::thread_sync::next_revision;
use crate::config::home::Home;
use crate::hub::HubClient;
use crate::hub::answer::Answer;
use crate::push::Event;
use crate::readers::agent_sessions::user_home;
use crate::sign_ins::{self, Place, Program, login_file, status, switch};
use crate::threads::runner::login;

/// The private file that keeps the revision of the report across restarts.
const REVISION: &str = "sign-in-states";
/// How often the switch is read for the report.
const LOOK: Duration = Duration::from_secs(5);
/// The status commands run at the start and at each 60th look: each 5 minutes.
const STATUS_EVERY: u32 = 60;
/// The wait after a request that failed, and while the switch permits no program.
const RETRY: Duration = Duration::from_secs(5);
/// The wait while no token can be used.
const IDLE: Duration = Duration::from_secs(30);
/// The wait after the hub refused the token, as a refused push waits (K8 Section 6).
const REFUSED: Duration = Duration::from_mins(10);
/// The longest one request may take: the hub holds it 25 seconds.
const LONGEST: Duration = Duration::from_secs(35);

/// How one round of the long request ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Round {
    /// The hub gave a request, and it got its one copy.
    Answered,
    /// No request came while the hub held it.
    Empty,
    /// The switch permits no program: no request.
    Off,
    /// No token can be used: no request.
    Idle,
    Failed,
    /// The hub refused the token or the device.
    Refused,
}

/// How long to wait after `round`: none after an answer of the hub (K8 Section 14.3).
const fn wait_after(round: Round) -> Option<Duration> {
    match round {
        Round::Answered | Round::Empty => None,
        Round::Off | Round::Failed => Some(RETRY),
        Round::Idle => Some(IDLE),
        Round::Refused => Some(REFUSED),
    }
}

/// Whether the status commands run at look `look`.
const fn status_due(look: u32) -> bool {
    look.is_multiple_of(STATUS_EVERY)
}

/// Starts the report and the long request in `tasks`. `env` tells whether the daemon is the
/// system unit, which cannot read the sign-in of a person (AIS-024).
pub(super) fn begin(
    tasks: &mut JoinSet<()>,
    (home, events, target): (&Home, mpsc::Sender<Event>, HubTarget),
    env: impl Fn(&str) -> Option<String>,
) {
    let place = Place {
        macos: cfg!(target_os = "macos"),
        system_unit: user_home(env).is_none(),
    };
    tasks.spawn(report(home.clone(), events, place));
    tasks.spawn(serve(home.clone(), target, place));
}

/// The state of each program; `unknown` for the system unit, which runs no command of a person.
async fn states(env: &[(String, String)], place: Place) -> Vec<(Program, SignInState)> {
    let mut found = Vec::new();
    for program in Program::ALL {
        let state = if place.system_unit {
            SignInState::Unknown
        } else {
            status::state(program, env).await
        };
        found.push((program, state));
    }
    found
}

/// Sends the report in the first batch after the start and after each change (K8 Section 14.2).
async fn report(home: Home, events: mpsc::Sender<Event>, place: Place) {
    let env = if place.system_unit {
        Vec::new()
    } else {
        login::environment(&login::of_the_daemon()).await
    };
    let (mut sent, mut known): (Option<Vec<SignInReport>>, Vec<_>) = (None, Vec::new());
    let mut look = 0_u32;
    loop {
        if status_due(look) {
            known = states(&env, place).await;
        }
        let rows = status::rows(&known, &switch::permitted(home.dir()), place);
        if sent.as_ref() != Some(&rows)
            && let Some(revision) = next_revision(&home, REVISION)
        {
            let list = SignIns {
                revision,
                programs: rows.clone(),
            };
            if events.send(Event::SignIns(list)).await.is_err() {
                return;
            }
            sent = Some(rows);
        }
        look = (look + 1) % STATUS_EVERY;
        tokio::time::sleep(LOOK).await;
    }
}

/// What one round of the long request needs.
struct Server {
    home: Home,
    target: HubTarget,
    place: Place,
    /// A client whose deadline outlasts the hold of the hub.
    hub: HubClient,
}

impl Server {
    async fn round(&self) -> Round {
        if switch::permitted(self.home.dir()).is_empty() {
            return Round::Off;
        }
        let Some(credential) = self.target.credential().await else {
            return Round::Idle;
        };
        let token = &credential.token;
        let requests = match self.hub.sign_in_requests(token, self.target.device).await {
            Answer::Accepted(Some(requests)) => requests.requests,
            Answer::Accepted(None) => return Round::Empty,
            Answer::Refused(RefusalCode::TokenRefused | RefusalCode::WrongDevice) => {
                return Round::Refused;
            }
            Answer::Refused(_) | Answer::Failed(_) => return Round::Failed,
        };
        for request in requests.into_iter().take(1) {
            let copy = self.answer(request).await;
            tracing::info!(
                program = copy.program.as_str(),
                state = ?copy.state,
                "the hub asked for the sign-in of a program"
            );
            // One time: after a failure the person asks again (K8 Section 14.4, step 7).
            let _ = self.hub.send_sign_in_copy(token, &copy).await;
        }
        Round::Answered
    }

    /// The copy for `request`, made on a blocking thread: the switch as it is now, then the file.
    async fn answer(&self, request: SignInRequest) -> SignInCopy {
        let (dir, place, device) = (
            self.home.dir().to_path_buf(),
            self.place,
            self.target.device,
        );
        let failed = SignInCopy::declined(device, &request, SignInCopyState::Unreadable);
        tokio::task::spawn_blocking(move || copy_for((dir, place, device), &request))
            .await
            .unwrap_or(failed)
    }
}

fn copy_for((dir, place, device): (PathBuf, Place, Uuid), request: &SignInRequest) -> SignInCopy {
    let permitted = switch::permitted(&dir);
    sign_ins::answer((device, request), &permitted, place, |program| {
        let user = rustix::process::getuid().as_raw();
        let home = login_file::home_of(user).ok_or(SignInCopyState::Missing)?;
        login_file::read(&home, program, user)
    })
}

/// Holds the long request while the daemon runs; ends when the enrolment cannot be read.
async fn serve(home: Home, target: HubTarget, place: Place) {
    let reading = home.clone();
    let Ok(Some(hub)) = tokio::task::spawn_blocking(move || client(&reading)).await else {
        tracing::warn!("the requests for sign-ins cannot reach the hub; no sign-in is copied");
        return;
    };
    let server = Server {
        home,
        target,
        place,
        hub,
    };
    loop {
        if let Some(wait) = wait_after(server.round().await) {
            tokio::time::sleep(wait).await;
        }
    }
}

fn client(home: &Home) -> Option<HubClient> {
    let config = home.read_config().ok()??;
    HubClient::reaching(config.hub.reach(), &home.link_socket(), LONGEST).ok()
}

#[cfg(test)]
mod tests {
    use super::{IDLE, REFUSED, RETRY, Round, STATUS_EVERY, status_due, wait_after};

    #[test]
    fn k8_14_3_the_daemon_asks_again_at_once_after_an_answer_and_later_after_a_failure() {
        assert_eq!(wait_after(Round::Answered), None);
        assert_eq!(wait_after(Round::Empty), None);
        assert_eq!(wait_after(Round::Off), Some(RETRY));
        assert_eq!(wait_after(Round::Failed), Some(RETRY));
        assert_eq!(wait_after(Round::Idle), Some(IDLE));
        assert_eq!(wait_after(Round::Refused), Some(REFUSED));
    }

    #[test]
    fn k8_14_2_the_status_commands_run_at_the_start_and_each_five_minutes() {
        assert!(status_due(0));
        assert!(!status_due(1));
        assert!(status_due(STATUS_EVERY));
    }
}
