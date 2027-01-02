//! The drive of the program of the vendor (K12 Sections 7.1 step 6, 7.3 and 7.5; TH193): the
//! program of the recipe, only with the SHA-256 of its pin, as the run user, in the workspace,
//! with `HOME`, `PATH`, `LANG` and the fixed environment of the recipe that turns its self-update
//! off, and the API key of the account for a program that reads one there (THR-344). Its lines go through the decoders of `crates/agent-threads`; each event becomes an entry of
//! the thread of the run, sent as `events`. A line of the program is read with a bound and never
//! logged; the prompt goes only to the program.

use std::{
    io,
    path::PathBuf,
    process::Stdio,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use agent_threads::drive;
use anima_runner_channel::{
    message::{Code, Program, from_runner::FromRunner},
    secret::Prompt,
};
use async_trait::async_trait;
use chrono::Utc;
use tokio::{
    io::{AsyncBufRead, AsyncBufReadExt as _},
    process::Child,
    sync::{mpsc, oneshot},
    time::timeout,
};
use uuid::Uuid;
use zeroize::Zeroize as _;

use super::{
    Drive, Ending, Prepared, code,
    control::Control,
    conversation::Conversation,
    failed,
    talk::{Decoder, Talk, read_lines},
    transcript::Transcript,
};
use crate::{
    children::Children,
    install::{self, Plan, Recipe},
    supervisor::runs::Runs,
};

/// How long a program has to end after its input closes, before `SIGKILL` (K12 Section 7.5).
pub const END_WAIT: Duration = Duration::from_secs(10);

/// The drive of the runner: the program of the catalogue, through `crates/agent-threads`.
pub struct Vendor {
    pub children: Children,
    /// `programs/` of the volume of the runner.
    pub programs: PathBuf,
    pub catalogue: &'static [Recipe],
    pub record: Arc<Mutex<Runs>>,
    pub outbound: mpsc::Sender<FromRunner>,
}

/// One line of the program.
#[derive(Debug, PartialEq, Eq)]
pub enum Line {
    Whole(Vec<u8>),
    /// A line over the bound; its bytes are dropped.
    TooLong,
    /// The output of the program closed.
    End,
}

/// The next line of `reader`, without its end, at most `most` bytes: the reader never holds more
/// than `most` bytes of one line, whatever the program writes.
///
/// # Errors
/// The error of the read.
pub async fn next_line<R: AsyncBufRead + Unpin>(reader: &mut R, most: usize) -> io::Result<Line> {
    let mut line = Vec::new();
    let mut over = false;
    loop {
        let buffer = reader.fill_buf().await?;
        if buffer.is_empty() {
            return Ok(match (over, line.is_empty()) {
                (true, _) => Line::TooLong,
                (false, true) => Line::End,
                (false, false) => Line::Whole(line),
            });
        }
        let (part, ended) = match buffer.iter().position(|byte| *byte == b'\n') {
            Some(at) => (&buffer[..at], Some(at + 1)),
            None => (buffer, None),
        };
        if !over && line.len() + part.len() <= most {
            line.extend_from_slice(part);
        } else {
            over = true;
            line = Vec::new();
        }
        let used = ended.unwrap_or(buffer.len());
        reader.consume(used);
        if ended.is_some() {
            return Ok(if over {
                Line::TooLong
            } else {
                Line::Whole(line)
            });
        }
    }
}

pub(in crate::supervisor) const fn program_of(program: Program) -> drive::Program {
    match program {
        Program::ClaudeCode => drive::Program::ClaudeCode,
        Program::Codex => drive::Program::Codex,
    }
}

/// The one turn of a run of a bot, or the session with the commands of a person.
async fn talk_until_end(
    talk: &mut Talk<'_>,
    opening: Vec<String>,
    commands: Option<mpsc::Receiver<super::Commanded>>,
) -> Ending {
    match commands {
        Some(mut commands) => talk.converse(opening, &mut commands).await,
        None => talk.turn(opening).await,
    }
}

/// The cause of a stop, or never when the record dropped its sender.
async fn stop_cause(stopped: oneshot::Receiver<Code>) -> Code {
    match stopped.await {
        Ok(cause) => cause,
        Err(_) => std::future::pending().await,
    }
}

/// Asks the program to end by closing its input, then ends it after [`END_WAIT`].
async fn end(mut child: Child, wait: Duration) {
    if timeout(wait, child.wait()).await.is_err() {
        drop(child.kill().await);
    }
}

impl Vendor {
    /// The plan of the program of `program`, only when its binary has the SHA-256 of its pin.
    async fn pinned(&self, program: Program) -> Result<Plan, Ending> {
        let plan = install::recipe(self.catalogue, program)
            .and_then(|recipe| install::plan(recipe, &self.programs))
            .ok_or_else(|| failed("step_failed"))?;
        let (binary, sha256) = (plan.binary.clone(), plan.recipe.binary_sha256);
        let pinned = tokio::task::spawn_blocking(move || install::pinned(&binary, &sha256))
            .await
            .unwrap_or(false);
        if pinned {
            Ok(plan)
        } else {
            Err(failed("program_mismatch"))
        }
    }

    fn spawn(&self, prepared: &Prepared, plan: &Plan) -> Result<Child, Ending> {
        let launch = drive::Launch {
            program: program_of(prepared.program),
            path: plan.binary.clone(),
            mode: prepared.mode,
            model: None,
            effort: None,
            session: drive::SessionStart::New(prepared.run),
            mcp_config: None,
        };
        let invocation = launch.invocation().map_err(|_| failed("step_failed"))?;
        let key = prepared
            .key
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let mut command = self.children.command(&invocation.program, prepared.user);
        command
            .args(&invocation.args)
            .env("HOME", &prepared.home)
            .env("LANG", "C.UTF-8")
            .envs(plan.recipe.environment.iter().copied())
            .envs(key.iter().map(|key| (key.name, key.value.as_str())))
            .current_dir(&prepared.workspace)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        command.spawn().map_err(|_| failed("step_failed"))
    }
}

#[async_trait]
impl Drive for Vendor {
    async fn drive(
        &self,
        prepared: &Prepared,
        prompt: &Prompt,
        stopped: oneshot::Receiver<Code>,
    ) -> Ending {
        let plan = match self.pinned(prepared.program).await {
            Ok(plan) => plan,
            Err(ending) => return ending,
        };
        let mut child = match self.spawn(prepared, &plan) {
            Ok(child) => child,
            Err(ending) => return ending,
        };
        let (Some(input), Some(output)) = (child.stdin.take(), child.stdout.take()) else {
            return failed("step_failed");
        };
        let mut words = drive::Prompt::plain(prompt.expose());
        let (conversation, opening) =
            Conversation::open(prepared.program, prepared.workspace.clone(), &words);
        let commands = prepared
            .commands
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let (lines, reading) = read_lines(output);
        let mut talk = Talk {
            run: prepared.run,
            input,
            lines,
            decoder: Decoder::of(prepared.program),
            conversation: conversation.in_mode(prepared.mode),
            transcript: Transcript::new(prepared.run, prepared.program, Utc::now()),
            prompt: &words,
            record: &self.record,
            outbound: &self.outbound,
            control: commands
                .is_some()
                .then(|| Control::new(prepared.program, Uuid::now_v7())),
            check: prepared.check.then_some(prepared.program),
        };
        let ending = tokio::select! {
            cause = stop_cause(stopped) => Ending { outcome: code("stopped"), cause: Some(cause) },
            ending = talk_until_end(&mut talk, opening, commands) => ending,
        };
        talk.close().await;
        drop(talk);
        reading.abort();
        words.text.zeroize();
        end(child, END_WAIT).await;
        ending
    }
}
