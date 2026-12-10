//! The drive of the program of the vendor (K12 Sections 7.1 step 6, 7.3 and 7.5; TH193): the
//! program of the recipe, only with the SHA-256 of its pin, as the run user, in the workspace,
//! with `HOME`, `PATH`, `LANG` and the fixed environment of the recipe that turns its self-update
//! off. Its lines go through the decoders of `crates/agent-threads`; each event becomes an entry of
//! the thread of the run, sent as `events`. A line of the program is read with a bound and never
//! logged; the prompt goes only to the program.

use std::{
    io,
    path::PathBuf,
    process::Stdio,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use agent_threads::drive::{self, ClaudeDecoder, CodexDecoder, DriveEvent, MAX_LINE, TurnOutcome};
use anima_runner_channel::{
    message::{Code, Program, from_runner::FromRunner},
    secret::Prompt,
};
use async_trait::async_trait;
use chrono::Utc;
use tokio::{
    io::{AsyncBufRead, AsyncBufReadExt as _, AsyncWriteExt as _, BufReader},
    process::{Child, ChildStdin, ChildStdout},
    sync::{mpsc, oneshot},
    time::timeout,
};
use uuid::Uuid;
use zeroize::{Zeroize as _, Zeroizing};

use super::{
    Drive, Ending, Prepared, code,
    conversation::{Conversation, Finish},
    failed,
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

enum Decoder {
    Claude(ClaudeDecoder),
    Codex(CodexDecoder),
}

impl Decoder {
    fn of(program: Program) -> Self {
        match program {
            Program::ClaudeCode => Self::Claude(ClaudeDecoder::new()),
            Program::Codex => Self::Codex(CodexDecoder::new()),
        }
    }

    fn read(&mut self, line: &[u8]) -> Vec<DriveEvent> {
        match self {
            Self::Claude(decoder) => decoder.read(line),
            Self::Codex(decoder) => decoder.read(line),
        }
    }
}

const fn program_of(program: Program) -> drive::Program {
    match program {
        Program::ClaudeCode => drive::Program::ClaudeCode,
        Program::Codex => drive::Program::Codex,
    }
}

fn ending_of(finish: Finish) -> Ending {
    match finish {
        Finish::Turn(TurnOutcome::Completed) => Ending {
            outcome: code("succeeded"),
            cause: None,
        },
        Finish::Turn(TurnOutcome::Interrupted | TurnOutcome::Failed) | Finish::Refused => {
            failed("step_failed")
        }
    }
}

/// The talk with one program: its pipes, its turn and its thread.
struct Talk<'run> {
    run: Uuid,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    decoder: Decoder,
    conversation: Conversation,
    transcript: Transcript,
    prompt: &'run drive::Prompt,
    record: &'run Mutex<Runs>,
    outbound: &'run mpsc::Sender<FromRunner>,
}

impl Talk<'_> {
    fn record(&self) -> std::sync::MutexGuard<'_, Runs> {
        self.record.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn write(&mut self, lines: Vec<String>) -> Result<(), Ending> {
        for line in lines {
            let mut line = Zeroizing::new(line);
            line.push('\n');
            self.input
                .write_all(line.as_bytes())
                .await
                .map_err(|_| failed("step_failed"))?;
        }
        self.input.flush().await.map_err(|_| failed("step_failed"))
    }

    /// Sends the entry of `event`, unless the events that wait for the hub are full.
    async fn send(&mut self, event: DriveEvent) -> Result<(), Ending> {
        let acked = self.record().acked(self.run);
        let frame = self
            .transcript
            .record(event, acked, Utc::now())
            .map_err(|_| Ending {
                outcome: code("stopped"),
                cause: Some(code("buffer_full")),
            })?;
        if let Some(events) = frame {
            self.record().sent(self.run, events.sequence);
            drop(self.outbound.send(FromRunner::Events(events)).await);
        }
        Ok(())
    }

    /// The turn, from the first lines to its end.
    async fn turn(&mut self, opening: Vec<String>) -> Ending {
        if let Err(ending) = self.write(opening).await {
            return ending;
        }
        loop {
            let line = match next_line(&mut self.output, MAX_LINE).await {
                Ok(Line::Whole(line)) => line,
                Ok(Line::TooLong | Line::End) | Err(_) => return failed("step_failed"),
            };
            if let Some(ending) = self.heard(&line).await {
                return ending;
            }
        }
    }

    /// The events of one line: each is answered and sent; the end of the turn comes after the
    /// last event of its line, so the thread holds the state that the line ended with.
    async fn heard(&mut self, line: &[u8]) -> Option<Ending> {
        let mut finished = None;
        for event in self.decoder.read(line) {
            let (lines, finish) = self.conversation.heard(&event, self.prompt);
            if let Err(ending) = self.write(lines).await {
                return Some(ending);
            }
            if let Err(ending) = self.send(event).await {
                return Some(ending);
            }
            finished = finished.or(finish);
        }
        finished.map(ending_of)
    }

    /// The last entry of the thread: the state `stopped`.
    async fn close(&mut self) {
        let acked = self.record().acked(self.run);
        if let Ok(events) = self.transcript.ended(acked, Utc::now()) {
            self.record().sent(self.run, events.sequence);
            drop(self.outbound.send(FromRunner::Events(events)).await);
        }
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
            mode: drive::Mode::FullAccess,
            model: None,
            effort: None,
            session: drive::SessionStart::New(prepared.run),
        };
        let invocation = launch.invocation().map_err(|_| failed("step_failed"))?;
        let mut command = self.children.command(&invocation.program, prepared.user);
        command
            .args(&invocation.args)
            .env("HOME", &prepared.home)
            .env("LANG", "C.UTF-8")
            .envs(plan.recipe.environment.iter().copied())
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
        let mut talk = Talk {
            run: prepared.run,
            input,
            output: BufReader::new(output),
            decoder: Decoder::of(prepared.program),
            conversation,
            transcript: Transcript::new(prepared.run, prepared.program, Utc::now()),
            prompt: &words,
            record: &self.record,
            outbound: &self.outbound,
        };
        let ending = tokio::select! {
            cause = stop_cause(stopped) => Ending { outcome: code("stopped"), cause: Some(cause) },
            ending = talk.turn(opening) => ending,
        };
        talk.close().await;
        drop(talk);
        words.text.zeroize();
        end(child, END_WAIT).await;
        ending
    }
}
