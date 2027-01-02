//! The calls of the person that sign an agent program of this computer in (THR-358).

use agent_threads::control::{
    Action, OneTime, Outcome, Refusal, RunState, SignInPhase, SignInWith, key_ok,
};
use agent_threads::drive::Program;
use uuid::Uuid;

use super::super::log::Kind;
use super::super::login::signing::{Signing, Start};
use super::super::login::{self, asking::Fault};
use super::super::socket::Caller;
use super::super::start::{Again, NewThread};
use super::super::{Runner, models};

impl Runner {
    pub(super) async fn sign_in_call(
        &mut self,
        action: Action,
        back: Caller,
    ) -> Result<(), Refusal> {
        match action {
            Action::SignIn {
                program,
                with,
                again,
                key,
            } => self.sign_in((program, with), again, key)?,
            Action::SendAgain { thread } => return self.send_first_again(thread, back).await,
            Action::CancelSignIn => {
                if let Some(signing) = &self.signing {
                    signing.cancel();
                }
            }
            _ => {}
        }
        back.answer(Outcome::SignIn {
            sign_in: self.signing.as_ref().map(Signing::row),
        });
        Ok(())
    }

    fn sign_in(
        &mut self,
        (program, with): (Program, SignInWith),
        again: bool,
        key: Option<OneTime>,
    ) -> Result<(), Refusal> {
        let keyed = key.as_ref().is_none_or(|key| key_ok(key.shown()));
        if !with.fits(program) || with.needs_key() != key.is_some() || !keyed {
            return Err(Refusal::BadValue);
        }
        if let Some(open) = self.signing.as_ref().filter(|signing| signing.open()) {
            let row = open.row();
            // A second window of the app shows the sign-in that runs.
            return if key.is_none() && (row.program, row.with) == (program, with) {
                Ok(())
            } else {
                Err(Refusal::CannotStart {
                    said: "A different sign-in is open. Finish or cancel it first.".to_owned(),
                })
            };
        }
        let path = login::find(program, &self.env, login::executable, login::trusted)
            .ok_or(Refusal::ProgramNotFound)?;
        let again = again || key.is_some();
        if !again && self.said.models.knows(program) {
            self.signing = Some(Signing::there_already(program, with));
            return Ok(());
        }
        let env = models::environment(program, self.env.clone(), &path);
        let sender = self.model_asks.sender.clone();
        let (asks, asks_env) = (path.clone(), env.clone());
        let check = move || {
            let (path, env, sender) = (asks.clone(), asks_env.clone(), sender.clone());
            async move {
                let listed = models::ask(program, path, env).await;
                let phase = match &listed {
                    Ok(_) => SignInPhase::SignedIn,
                    Err(Fault::NoModels) => SignInPhase::NoModels,
                    Err(_) => SignInPhase::Failed,
                };
                // A runner that ended does not need the list.
                let _ = sender.send((program, listed)).await;
                phase
            }
        };
        let start = Start {
            program,
            with,
            path,
            env,
            key,
            look_first: !again && !self.model_asks.nobody_in(program),
        };
        self.note(Kind::Start, None, "a sign-in to a program");
        self.signing = Some(Signing::start(start, check));
        Ok(())
    }

    /// A start of `program` stopped because nobody is signed in: what the program said of its
    /// models before is not true now.
    pub(in crate::threads::runner) fn nobody_signed_in(&mut self, program: Program) {
        self.said.models.forget(program);
        self.model_asks.signed_out(program);
    }

    /// Whether a start that did not end yet has the prompt of `thread`. A start that the holder
    /// lost has no thread any more, and its prompt can go again.
    pub(in crate::threads::runner) fn goes_again(&mut self, thread: Uuid) -> bool {
        let threads = &self.threads;
        self.again.retain(|new, _| threads.contains_key(new));
        self.again.values().any(|again| again.thread == thread) || self.asks.sends_again(thread)
    }

    /// The first prompt of `thread` in a new thread of the same kind.
    async fn send_first_again(&mut self, thread: Uuid, back: Caller) -> Result<(), Refusal> {
        let goes = self.goes_again(thread);
        let old = self.threads.get(&thread).ok_or(Refusal::UnknownThread)?;
        if !old.row.signed_out || old.row.state != RunState::Stopped {
            return Err(Refusal::NotRunning);
        }
        if old.row.parent.is_some() {
            return Err(Refusal::CannotStart {
                said: "An agent started this thread. Ask that agent to start it again.".to_owned(),
            });
        }
        if goes {
            return Err(Refusal::CannotStart {
                said: "This prompt goes to a new thread now.".to_owned(),
            });
        }
        let prompt = old.unsent().ok_or_else(|| Refusal::CannotStart {
            said: "Anima does not keep a prompt when it restarts. Start a new thread.".to_owned(),
        })?;
        let new = NewThread::again(old, Again { thread, prompt });
        self.start(new, back).await
    }
}
