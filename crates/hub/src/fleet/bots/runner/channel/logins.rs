//! The sign-ins of the hub itself that a person has open (K12 Section 8.4, IT-3): one for each
//! program, in memory only. The subscription of the person holds the [`Feed`]; when it is dropped
//! the hub sends `loginCancel`, so no sign-in outlives the client that shows it. A report of a
//! sign-in that ended is dropped, and the bytes that it holds are wiped.
//!
//! The address and the code of a challenge are checked here again with the fixed pages of
//! `agent_threads`: the hub does not trust the check of the runner. No log names either (LOG-007).

use std::sync::{MutexGuard, PoisonError};

use agent_threads::managed::provider_login::challenge;
use anima_runner_channel::{
    message::{
        FromHub, Program,
        login::{Challenge, Login, LoginCancel, LoginDone, LoginReply, LoginState, LoginStep},
    },
    secret::{LoginCode, SignIn},
};
use tokio::sync::mpsc;
use uuid::Uuid;

use super::{Link, Unavailable};
use crate::ids::AgentAccountId;

/// The reports that wait for the subscription; one sign-in has at most four.
const REPORTS: usize = 8;

/// What the runner said about a sign-in.
pub enum Report {
    /// A step with no challenge.
    Step(LoginState),
    /// The page of the vendor, and the code to enter there for a program that shows one.
    Challenge(Challenge),
    /// The login file of the program.
    Done(SignIn),
}

struct Open {
    login: Uuid,
    program: Program,
    reports: mpsc::Sender<Report>,
}

/// The open sign-ins, behind a lock that no `await` holds.
#[derive(Default)]
pub struct Logins(Vec<Open>);

/// Why no sign-in starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Closed {
    #[error("a sign-in of this program is open")]
    Open,
    #[error(transparent)]
    Unavailable(#[from] Unavailable),
}

/// The page is the one of the vendor of `program`, with a code only where that vendor needs one.
fn of_vendor(program: Program, challenge: &Challenge) -> bool {
    match (program, &challenge.code) {
        (Program::Codex, Some(code)) => {
            challenge.url == challenge::CODEX_PAGE && challenge::codex_code(code.0.expose())
        }
        (Program::ClaudeCode, None) => challenge::claude_page(&challenge.url),
        _ => false,
    }
}

impl Logins {
    fn report(&mut self, login: Uuid, report: impl FnOnce(Program) -> Report) {
        let Some(at) = self.0.iter().position(|open| open.login == login) else {
            return;
        };
        let report = report(self.0[at].program);
        // A full queue is a runner that repeats itself: its sign-in ends.
        if self.0[at].reports.try_send(report).is_err() {
            self.0.remove(at);
        }
    }

    pub(super) fn step(&mut self, step: LoginStep) {
        let LoginStep {
            login,
            state,
            challenge,
        } = step;
        self.report(login, |program| match challenge {
            None => Report::Step(state),
            Some(challenge) if of_vendor(program, &challenge) => Report::Challenge(challenge),
            Some(_) => {
                tracing::warn!(
                    job = "runner",
                    program = program.as_str(),
                    "a sign-in named a page that is not of the vendor"
                );
                Report::Step(LoginState::Failed)
            }
        });
    }

    pub(super) fn done(&mut self, done: LoginDone) {
        self.report(done.login, |_| Report::Done(done.sign_in));
    }

    /// The channel ended: no sign-in goes on, and each feed closes.
    pub(super) fn lost(&mut self) {
        self.0.clear();
    }
}

/// The reports of one sign-in; the sign-in ends when this is dropped.
pub struct Feed {
    link: Link,
    login: Uuid,
    reports: mpsc::Receiver<Report>,
}

impl Feed {
    /// The next report; `None` when the channel to the runner ended.
    pub async fn next(&mut self) -> Option<Report> {
        self.reports.recv().await
    }
}

impl Drop for Feed {
    fn drop(&mut self) {
        let mut logins = self.link.logins();
        let before = logins.0.len();
        logins.0.retain(|open| open.login != self.login);
        let held = logins.0.len() < before;
        drop(logins);
        // The runner drops a cancel of a sign-in that ended, and ends each one with the channel.
        let cancel = FromHub::LoginCancel(LoginCancel { login: self.login });
        if held && self.link.queue(cancel).is_err() {
            tracing::info!(job = "runner", "a loginCancel found no channel");
        }
    }
}

impl Link {
    pub(super) fn logins(&self) -> MutexGuard<'_, Logins> {
        self.shared
            .logins
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts the sign-in `login` of `program` for `account` on the runner (K12 Section 8.4).
    ///
    /// # Errors
    /// [`Closed`]: a sign-in of this program is open, or the runner has no channel.
    pub fn login(
        &self,
        login: Uuid,
        (program, account): (Program, AgentAccountId),
    ) -> Result<Feed, Closed> {
        let (sender, reports) = mpsc::channel(REPORTS);
        {
            let mut logins = self.logins();
            if logins.0.iter().any(|open| open.program == program) {
                return Err(Closed::Open);
            }
            logins.0.push(Open {
                login,
                program,
                reports: sender,
            });
        }
        let feed = Feed {
            link: self.clone(),
            login,
            reports,
        };
        self.queue(FromHub::Login(Login {
            login,
            program,
            account: account.into(),
        }))?;
        Ok(feed)
    }

    /// Gives the code of the person to the sign-in `login`.
    ///
    /// # Errors
    /// [`Unavailable`].
    pub fn login_reply(&self, login: Uuid, code: LoginCode) -> Result<(), Unavailable> {
        self.queue(FromHub::LoginReply(LoginReply { login, code }))
    }
}
