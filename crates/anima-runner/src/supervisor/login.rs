//! A sign-in of the hub itself (K12 Section 8.4): the program of the vendor signs in here, as the
//! login user, in a home of its own in `/runs`; a person approves at the vendor; the login file
//! goes to the hub as `loginDone`. One sign-in runs at a time and a later one waits for its turn.
//! Each ends after [`LIMIT`], at a `loginCancel`, at the end of the channel or at the stop of the
//! container. Then each process of the login user ends and the home is deleted.
//!
//! No log names the vendor page, a code, the home or a byte of the login file (LOG-007).

mod talk;

use std::{
    collections::BTreeMap,
    path::PathBuf,
    process::Stdio,
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};

use anima_runner_channel::{
    message::{
        InstallOutcome, Program,
        from_hub::Install,
        from_runner::FromRunner,
        login::{Challenge, Login, LoginDone, LoginReply, LoginState, LoginStep},
    },
    secret::{LoginCode, SignIn},
};
use tokio::{
    io::AsyncReadExt as _,
    sync::{Mutex as Turn, mpsc, watch},
    time::{Instant, sleep_until, timeout},
};
use uuid::Uuid;

use super::life::refresh::login_file;
use crate::{
    install::{self, Installer, Plan},
    place,
    privilege::Identity,
    processes,
};

/// The longest sign-in, from its `login` to its end (K12 Section 8.4).
pub const LIMIT: Duration = Duration::from_mins(10);
/// The most sign-ins that the runner holds: one for each program, and the one before it that ends.
const MOST: usize = 4;
/// The longest step of a helper that makes or deletes the home.
const HELPER_LIMIT: Duration = Duration::from_secs(10);
/// The rounds of `SIGKILL` to the processes of the login user.
const SWEEP_ROUNDS: u32 = 50;

/// The hub's end of one live sign-in.
struct Held {
    replies: mpsc::Sender<LoginCode>,
    cancelled: watch::Sender<bool>,
}

/// The sign-ins of the hub that live on this runner.
pub struct Logins {
    /// The programs of the catalogue and their install.
    pub installer: Arc<Installer>,
    /// The login user (K12 Section 2.2), which no run and no install uses.
    pub user: Identity,
    pub runs_folder: PathBuf,
    pub outbound: mpsc::Sender<FromRunner>,
    pub limit: Duration,
    live: Mutex<BTreeMap<Uuid, Held>>,
    turn: Turn<()>,
}

/// How one sign-in ended.
enum Ending {
    Done(SignIn),
    Not(LoginState),
}

impl Logins {
    #[must_use]
    pub fn new(
        installer: Arc<Installer>,
        user: Identity,
        runs_folder: PathBuf,
        outbound: mpsc::Sender<FromRunner>,
    ) -> Self {
        Self {
            installer,
            user,
            runs_folder,
            outbound,
            limit: LIMIT,
            live: Mutex::default(),
            turn: Turn::default(),
        }
    }

    fn held(&self) -> MutexGuard<'_, BTreeMap<Uuid, Held>> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether no sign-in lives.
    #[must_use]
    pub fn idle(&self) -> bool {
        self.held().is_empty()
    }

    /// Starts the sign-in of `login` in a task of its own; `failed` when the runner holds this one
    /// or too many already.
    pub fn begin(self: &Arc<Self>, login: &Login) -> Option<FromRunner> {
        let id = login.login;
        let (reply, replies) = mpsc::channel(1);
        let (cancel, cancelled) = watch::channel(false);
        {
            let mut live = self.held();
            if live.len() >= MOST || live.contains_key(&id) {
                return Some(step(id, LoginState::Failed));
            }
            let held = Held {
                replies: reply,
                cancelled: cancel,
            };
            live.insert(id, held);
        }
        let (logins, program) = (Arc::clone(self), login.program);
        tokio::spawn(async move {
            let ending = logins.live((id, program), replies, cancelled).await;
            logins.held().remove(&id);
            let word = match &ending {
                Ending::Done(_) => "done",
                Ending::Not(LoginState::Expired) => "expired",
                Ending::Not(LoginState::Cancelled) => "cancelled",
                Ending::Not(_) => "failed",
            };
            tracing::info!(
                program = program.as_str(),
                outcome = word,
                "runner.login.ended"
            );
            let frame = match ending {
                Ending::Done(sign_in) => FromRunner::LoginDone(LoginDone { login: id, sign_in }),
                Ending::Not(state) => step(id, state),
            };
            drop(logins.outbound.send(frame).await);
        });
        None
    }

    /// Gives the code of the person to its sign-in. A second code, or one for a sign-in that
    /// ended, is dropped and wiped.
    pub fn reply(&self, reply: LoginReply) {
        if let Some(held) = self.held().get(&reply.login) {
            drop(held.replies.try_send(reply.code));
        }
    }

    /// Ends the sign-in `login`.
    pub fn cancel(&self, login: Uuid) {
        if let Some(held) = self.held().get(&login) {
            held.cancelled.send_replace(true);
        }
    }

    /// Ends each sign-in: the channel ended, so no person can finish one.
    pub fn cancel_all(&self) {
        for held in self.held().values() {
            held.cancelled.send_replace(true);
        }
    }

    /// One sign-in from its turn to its clean-up.
    async fn live(
        &self,
        (id, program): (Uuid, Program),
        replies: mpsc::Receiver<LoginCode>,
        mut cancelled: watch::Receiver<bool>,
    ) -> Ending {
        let deadline = Instant::now() + self.limit;
        let end = async {
            tokio::select! {
                _ = cancelled.wait_for(|cancelled| *cancelled) => LoginState::Cancelled,
                () = sleep_until(deadline) => LoginState::Expired,
            }
        };
        tokio::pin!(end);
        let _turn = tokio::select! {
            state = &mut end => return Ending::Not(state),
            turn = self.turn.lock() => turn,
        };
        let plan = tokio::select! {
            state = &mut end => return Ending::Not(state),
            plan = self.program((id, program)) => plan,
        };
        match plan {
            Some(plan) => self.at_home((id, &plan), replies, end).await,
            None => Ending::Not(LoginState::Failed),
        }
    }

    /// The sign-in of the program of `plan` in a fresh home, until it ends or `end` does; then the
    /// home is deleted.
    async fn at_home(
        &self,
        (id, plan): (Uuid, &Plan),
        replies: mpsc::Receiver<LoginCode>,
        end: impl Future<Output = LoginState>,
    ) -> Ending {
        // Not cancelled half-way: the name of the home must be known to delete it.
        let Some(home) = self.home(plan.recipe.program).await else {
            self.sweep().await;
            return Ending::Not(LoginState::Failed);
        };
        let ended = tokio::select! {
            state = end => Some(state),
            signed_in = self.talk((id, plan), &home, replies) => {
                signed_in.is_none().then_some(LoginState::Failed)
            }
        };
        let ending = match ended {
            None => self.signed_in(plan.recipe.program, &home).await,
            Some(state) => Ending::Not(state),
        };
        self.clean(&home).await;
        ending
    }

    /// The login file that the program left, read as the login user.
    async fn signed_in(&self, program: Program, home: &str) -> Ending {
        let children = &self.installer.children;
        login_file(children, &self.runs_folder, program, (self.user, home))
            .await
            .and_then(SignIn::new)
            .map_or(Ending::Not(LoginState::Failed), Ending::Done)
    }

    async fn step(&self, login: Uuid, state: LoginState) {
        drop(self.outbound.send(step(login, state)).await);
    }

    async fn challenge(&self, login: Uuid, challenge: Challenge) {
        let step = LoginStep {
            login,
            state: LoginState::Challenge,
            challenge: Some(challenge),
        };
        drop(self.outbound.send(FromRunner::LoginStep(step)).await);
    }

    /// The program of the catalogue with the SHA-256 of its pin, installed first when it is not
    /// there. The install runs in a task of its own, so the end of the sign-in never leaves half
    /// a program; its `installed` frame goes to the hub as for each install (BOT-062).
    async fn program(&self, (id, program): (Uuid, Program)) -> Option<Plan> {
        let installer = &self.installer;
        let recipe = install::recipe(installer.catalogue, program)?;
        let plan = install::plan(recipe, &installer.programs)?;
        if std::fs::symlink_metadata(&plan.binary).is_err() {
            self.step(id, LoginState::Installing).await;
            let (installer, outbound) = (Arc::clone(installer), self.outbound.clone());
            let install = Install {
                request: id,
                program,
            };
            let task = tokio::spawn(async move {
                let frame = install::installed(&installer, install).await?;
                let there = frame.outcome != InstallOutcome::Failed;
                drop(outbound.send(FromRunner::Installed(frame)).await);
                there.then_some(())
            });
            task.await.ok()??;
        }
        install::checked(&plan).await.ok()?;
        Some(plan)
    }

    /// A fresh home of the login user, by its name, after each process of that user ended.
    async fn home(&self, program: Program) -> Option<String> {
        if !self.sweep().await {
            return None;
        }
        let mut command = self.installer.children.helper(self.user, "login-home");
        command
            .arg(program.as_str())
            .arg(&self.runs_folder)
            .stdout(Stdio::piped());
        let mut child = command.spawn().ok()?;
        let mut output = child.stdout.take()?;
        let mut name = String::new();
        let made = async {
            (&mut output)
                .take(64)
                .read_to_string(&mut name)
                .await
                .ok()?;
            child.wait().await.ok()
        };
        let status = timeout(HELPER_LIMIT, made).await.ok()??;
        let name = name.trim_end();
        (status.success() && place::plain_name(name)).then(|| name.to_owned())
    }

    /// Ends each process of the login user; whether none is left.
    async fn sweep(&self) -> bool {
        let (proc, user) = (self.installer.proc.clone(), self.user.0);
        let ended =
            tokio::task::spawn_blocking(move || processes::end_all(&proc, user, SWEEP_ROUNDS))
                .await;
        matches!(ended, Ok(Ok(true)))
    }

    /// Ends the processes of the login user and deletes the home; a home that stays is logged.
    async fn clean(&self, home: &str) {
        let ended = self.sweep().await;
        let mut command = self.installer.children.helper(self.user, "login-clean");
        command.arg(&self.runs_folder).arg(home);
        drop(timeout(HELPER_LIMIT, command.status()).await);
        if !ended || !place::absent(&self.runs_folder, home) {
            tracing::error!(cause = "cleanup", "runner.login");
        }
    }
}

const fn step(login: Uuid, state: LoginState) -> FromRunner {
    FromRunner::LoginStep(LoginStep {
        login,
        state,
        challenge: None,
    })
}
