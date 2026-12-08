//! The life of one run (K12 Sections 7.1, 7.5 and 7.6): the place as the run user with the
//! secrets through a pipe, the clone with the credential helper, the drive of the program, and
//! the clean-up with its checks by name and by user. The secrets leave the supervisor's memory
//! when the pipe is written. No step logs a name, a path, a secret or the prompt.

use std::{
    path::PathBuf,
    process::Stdio,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use anima_runner_channel::message::{
    Cleaned, Code, Program, RunState,
    from_hub::{Git, SignInCopy, Start, Workspace},
    from_runner::{Cleanup, Ended, FromRunner, RunResult, State},
};
use anima_runner_channel::secret::Prompt;
use async_trait::async_trait;
use tokio::{
    io::{AsyncReadExt as _, AsyncWriteExt as _},
    sync::{mpsc, oneshot},
    time::{Instant, timeout},
};
use uuid::Uuid;

use super::runs::Runs;
use crate::{
    children::Children,
    place::{self, Names},
    privilege::{self, Identity},
    processes,
    slots::Slot,
};

/// What the drive gives the program: its user, its home and its workspace.
pub struct Prepared {
    pub run: Uuid,
    pub program: Program,
    pub user: Identity,
    pub home: PathBuf,
    pub workspace: PathBuf,
    /// The repository, its base and the branch of the run, when the project has one.
    pub repository: Option<Workspace>,
}

/// How a run ended: the outcome and cause of K10 Section 7.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ending {
    pub outcome: Code,
    pub cause: Option<Code>,
}

/// The drive of the program of a run (K12 Section 7.1 step 6, `crates/agent-threads`).
#[async_trait]
pub trait Drive: Send + Sync {
    /// Runs the program until it ends or `stopped` gives a cause.
    async fn drive(
        &self,
        prepared: &Prepared,
        prompt: &Prompt,
        stopped: oneshot::Receiver<Code>,
    ) -> Ending;
}

/// The drive of TH193, which is not built: each run ends at step 6 with `step_failed`.
pub struct Unbuilt;

#[async_trait]
impl Drive for Unbuilt {
    async fn drive(&self, _: &Prepared, _: &Prompt, _: oneshot::Receiver<Code>) -> Ending {
        Ending {
            outcome: code("failed"),
            cause: Some(code("step_failed")),
        }
    }
}

pub(super) fn code(word: &str) -> Code {
    Code::new(word).unwrap_or_else(|| unreachable!("{word} is a fixed code"))
}

/// What a run needs of the supervisor.
pub struct Life {
    pub children: Children,
    pub runs_folder: PathBuf,
    pub work_folder: PathBuf,
    pub proc: PathBuf,
    pub first_run: u32,
    pub drive: Arc<dyn Drive>,
    pub record: Arc<Mutex<Runs>>,
    pub outbound: mpsc::Sender<FromRunner>,
}

fn failed(cause: &str) -> Ending {
    Ending {
        outcome: code("failed"),
        cause: Some(code(cause)),
    }
}

impl Life {
    fn record(&self) -> std::sync::MutexGuard<'_, Runs> {
        self.record.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn report(&self, run: Uuid, state: RunState, cause: Option<Code>) {
        self.record().set_state(run, state);
        drop(
            self.outbound
                .send(FromRunner::State(State { run, state, cause }))
                .await,
        );
    }

    /// Steps 3 and 4: the place as the run user, with the sign-in and the token through a pipe.
    async fn prepare(&self, start: &Secrets<'_>, user: Identity) -> Result<Names, Ending> {
        let mut command = self.children.helper(user, "prepare");
        command
            .arg(start.program.as_str())
            .arg(&self.runs_folder)
            .arg(&self.work_folder)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        let mut child = command.spawn().map_err(|_| failed("isolation_failed"))?;
        let holds_none = child
            .id()
            .and_then(|pid| privilege::held_by(pid).ok())
            .is_none_or(|held| held.none());
        if !holds_none {
            drop(child.kill().await);
            return Err(failed("isolation_failed"));
        }
        let bytes = place::pipe_bytes(
            start.sign_in.bytes.expose(),
            start.git.map(|git| git.token.expose()),
        );
        let mut input = child.stdin.take().ok_or_else(|| failed("secret_failed"))?;
        input
            .write_all(&bytes)
            .await
            .map_err(|_| failed("secret_failed"))?;
        drop((input, bytes));
        let mut output = String::new();
        if let Some(mut stdout) = child.stdout.take() {
            drop(stdout.read_to_string(&mut output).await);
        }
        let status = child.wait().await.map_err(|_| failed("secret_failed"))?;
        let mut lines = output.lines();
        match (status.success(), lines.next(), lines.next()) {
            (true, Some(home), Some(workspace))
                if place::plain_name(home) && place::plain_name(workspace) =>
            {
                Ok(Names {
                    home: home.to_owned(),
                    workspace: workspace.to_owned(),
                })
            }
            _ => Err(failed("secret_failed")),
        }
    }

    /// Step 5: the clone and the branch, with the token through the credential helper only.
    async fn clone_repository(&self, prepared: &Prepared) -> Result<(), Ending> {
        let Some(workspace) = &prepared.repository else {
            return Ok(());
        };
        let helper = format!("!{} credential", self.children.program.display());
        let git = |arguments: &[&str]| {
            let mut command = self
                .children
                .command(std::path::Path::new("git"), prepared.user);
            command
                .env("HOME", &prepared.home)
                .env("GIT_TERMINAL_PROMPT", "0")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .args([
                    "-c",
                    "credential.helper=",
                    "-c",
                    &format!("credential.helper={helper}"),
                    "-c",
                    "core.hooksPath=/dev/null",
                ])
                .args(arguments)
                .current_dir(&prepared.workspace);
            command
        };
        let clone = [
            "clone",
            "--quiet",
            "--single-branch",
            "--branch",
            &workspace.base,
            "--",
            &workspace.repository,
            ".",
        ];
        let switch = ["switch", "--quiet", "--create", &workspace.branch];
        for arguments in [&clone[..], &switch[..]] {
            let status = git(arguments)
                .status()
                .await
                .map_err(|_| failed("step_failed"))?;
            if !status.success() {
                return Err(failed("step_failed"));
            }
        }
        Ok(())
    }

    /// Steps 5 to 7: the clone, then the program until it ends, is stopped or reaches the
    /// longest time of the run.
    async fn run_program(
        &self,
        prepared: &Prepared,
        prompt: &Prompt,
        (seconds, stopped): (u32, oneshot::Receiver<Code>),
    ) -> Ending {
        if let Err(ending) = self.clone_repository(prepared).await {
            return ending;
        }
        self.report(prepared.run, RunState::Running, None).await;
        let limit = Duration::from_secs(u64::from(seconds));
        timeout(limit, self.drive.drive(prepared, prompt, stopped))
            .await
            .unwrap_or_else(|_| Ending {
                outcome: code("stopped"),
                cause: Some(code("timed_out")),
            })
    }

    /// Step 7 of K12 Section 7.6: the end of each process, the clean-up as the run user, and the
    /// checks by user and by name.
    async fn clean(&self, user: Identity, names: Option<&Names>) -> (Cleanup, bool) {
        let proc = self.proc.clone();
        let ended =
            tokio::task::spawn_blocking(move || processes::end_all(&proc, user.0, 50)).await;
        let no_process = matches!(ended, Ok(Ok(true)));
        let Some(names) = names else {
            let cleanup = Cleanup {
                home: Cleaned::Deleted,
                workspace: Cleaned::Deleted,
                sign_in: Cleaned::Deleted,
            };
            return (cleanup, no_process);
        };
        let mut command = self.children.helper(user, "clean");
        command
            .arg(&self.runs_folder)
            .arg(&self.work_folder)
            .arg(&names.home)
            .arg(&names.workspace);
        drop(command.status().await);
        let home = place::absent(&self.runs_folder, &names.home);
        let workspace = place::absent(&self.work_folder, &names.workspace);
        let word = |deleted: bool| {
            if deleted {
                Cleaned::Deleted
            } else {
                Cleaned::Failed
            }
        };
        let cleanup = Cleanup {
            home: word(home),
            workspace: word(workspace),
            sign_in: word(home),
        };
        (cleanup, no_process && home && workspace)
    }
}

/// The secrets of a start, which the supervisor holds only until the end of step 4.
pub(super) struct Secrets<'start> {
    program: Program,
    sign_in: &'start SignInCopy,
    git: Option<&'start Git>,
}

async fn place_of(
    life: &Life,
    start: Start,
    user: Identity,
) -> (Result<(Names, Prepared), Ending>, Prompt, u32) {
    let Start {
        run,
        program,
        prompt,
        workspace,
        git,
        sign_in,
        limits,
        ..
    } = start;
    let names = life
        .prepare(
            &Secrets {
                program,
                sign_in: &sign_in,
                git: git.as_ref(),
            },
            user,
        )
        .await;
    drop((sign_in, git));
    let placed = names.map(|names| {
        let prepared = Prepared {
            run,
            program,
            user,
            home: life.runs_folder.join(&names.home),
            workspace: life.work_folder.join(&names.workspace),
            repository: workspace,
        };
        (names, prepared)
    });
    (placed, prompt, limits.seconds)
}

/// The life of `start` in `slot`, from `preparing` to `ended`.
pub async fn live(
    life: Arc<Life>,
    start: Box<Start>,
    slot: Slot,
    stopped: oneshot::Receiver<Code>,
) {
    let (began, run) = (Instant::now(), start.run);
    let user = Identity(slot.user(life.first_run));
    life.report(run, RunState::Preparing, None).await;
    let (placed, prompt, seconds) = place_of(&life, *start, user).await;
    let ending = match &placed {
        Err(ending) => ending.clone(),
        Ok((_, prepared)) => {
            life.run_program(prepared, &prompt, (seconds, stopped))
                .await
        }
    };
    drop(prompt);
    let (cleanup, clean) = life
        .clean(user, placed.as_ref().ok().map(|(names, _)| names))
        .await;
    life.record().finish(run, slot, clean);
    let result = RunResult {
        outcome: ending.outcome,
        cause: ending.cause,
        seconds: began.elapsed().as_secs(),
        cleanup,
    };
    drop(
        life.outbound
            .send(FromRunner::Ended(Ended { run, result }))
            .await,
    );
}
