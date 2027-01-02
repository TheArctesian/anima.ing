//! The sign-in of the person to an agent program of this computer (THR-358): the program of the
//! vendor runs by itself and keeps its own login. The runner reads only the page and the code that
//! [`agent_threads::control::page_ok`] knows, and the end. One sign-in runs at a time.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent_threads::control::{LONGEST_SIGN_IN, OneTime, SignInPhase, SignInRow, SignInWith};
use agent_threads::drive::Program;

mod copilot;
mod opencode;
mod program;

/// How the flow of a vendor ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Done,
    Refused,
    Expired,
    Failed,
}

/// What a sign-in starts.
#[derive(Clone, Debug)]
pub struct Start {
    pub program: Program,
    pub with: SignInWith,
    pub path: PathBuf,
    pub env: Vec<(String, String)>,
    /// The API key that the person typed, when `with` needs one.
    pub key: Option<OneTime>,
    /// Whether the program is asked first if somebody is signed in already.
    pub look_first: bool,
}

/// Where the task of a sign-in says how it stands.
#[derive(Clone, Debug)]
struct Stand(Arc<Mutex<SignInPhase>>);

impl Stand {
    fn now(&self) -> SignInPhase {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The last step begins: the vendor or the person gave what the program keeps. False after a
    /// cancel. A cancel that comes later does not say that nothing was kept.
    fn checks(&self) -> bool {
        self.is(SignInPhase::Checking);
        self.now() == SignInPhase::Checking
    }

    /// Ends a sign-in that the vendor did not take yet.
    fn cancels(&self) -> bool {
        let mut now = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let early = matches!(*now, SignInPhase::Starting | SignInPhase::Waiting { .. });
        if early {
            *now = SignInPhase::Cancelled;
        }
        early
    }

    /// An end stays: a cancel can come while the task says its last word.
    fn is(&self, phase: SignInPhase) {
        let mut now = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if !now.ended() {
            *now = phase;
        }
    }
}

/// The newest sign-in of the runner. Its programs end with it.
#[derive(Debug)]
pub struct Signing {
    program: Program,
    with: SignInWith,
    stand: Stand,
    task: Option<tokio::task::AbortHandle>,
}

impl Signing {
    /// A sign-in that did not have to start.
    pub fn there_already(program: Program, with: SignInWith) -> Self {
        Self {
            program,
            with,
            stand: Stand(Arc::new(Mutex::new(SignInPhase::AlreadySignedIn))),
            task: None,
        }
    }

    /// Starts the flow of the vendor. `check` asks the program whether it can work now: when the
    /// vendor took the sign-in, its answer is the end.
    pub fn start<C>(mut start: Start, check: impl Fn() -> C + Send + Sync + 'static) -> Self
    where
        C: Future<Output = SignInPhase> + Send,
    {
        let (program, with) = (start.program, start.with);
        let stand = Stand(Arc::new(Mutex::new(SignInPhase::Starting)));
        let said = stand.clone();
        let task = tokio::spawn(async move {
            if start.look_first && check().await == SignInPhase::SignedIn {
                said.is(SignInPhase::AlreadySignedIn);
                return;
            }
            let longest = Duration::from_secs(LONGEST_SIGN_IN);
            let end = tokio::time::timeout(longest, flow(&mut start, &said))
                .await
                .unwrap_or(End::Expired);
            said.is(match end {
                End::Done => {
                    said.is(SignInPhase::Checking);
                    check().await
                }
                End::Refused => SignInPhase::Refused,
                End::Expired => SignInPhase::Expired,
                End::Failed => SignInPhase::Failed,
            });
        });
        Self {
            program,
            with,
            stand,
            task: Some(task.abort_handle()),
        }
    }

    pub fn row(&self) -> SignInRow {
        SignInRow {
            program: self.program,
            with: self.with,
            phase: self.stand.now(),
        }
    }

    pub fn open(&self) -> bool {
        !self.stand.now().ended()
    }

    /// Ends the flow. A sign-in that the vendor took already is not undone.
    pub fn cancel(&self) {
        if self.stand.cancels() {
            self.stop();
        }
    }

    fn stop(&self) {
        if let Some(task) = &self.task {
            task.abort();
        }
    }
}

impl Drop for Signing {
    fn drop(&mut self) {
        self.stop();
    }
}

async fn flow(start: &mut Start, stand: &Stand) -> End {
    let end = match start.program {
        Program::Copilot => copilot::sign_in(start, stand).await,
        Program::Opencode => opencode::sign_in(start, stand).await,
        Program::ClaudeCode | Program::Codex | Program::Grok => None,
    };
    end.unwrap_or(End::Failed)
}

#[cfg(test)]
mod tests;
