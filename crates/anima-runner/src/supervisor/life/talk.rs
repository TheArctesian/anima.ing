//! The talk with one program (K12 Sections 7.1 step 6 and 7.3): the lines that go to its input,
//! the lines that come from its output through the decoders of `crates/agent-threads`, and the
//! entry of the thread of the run of each event. Its output is read by a task of its own into a
//! bounded queue, so the drive can wait on it and on a command at once and lose no part of a line.
//! A line of the program is never logged; each line to it is wiped after it is written.

use std::{
    io,
    sync::{Mutex, PoisonError},
};

use agent_threads::drive::{self, ClaudeDecoder, CodexDecoder, DriveEvent, MAX_LINE, TurnOutcome};
use anima_runner_channel::message::{Program, from_runner::FromRunner};
use chrono::Utc;
use tokio::{
    io::{AsyncWriteExt as _, BufReader},
    process::{ChildStdin, ChildStdout},
    sync::mpsc,
    task::JoinHandle,
};
use uuid::Uuid;
use zeroize::Zeroizing;

use super::{
    Ending, code,
    control::{Control, declined},
    conversation::{Conversation, Finish},
    failed,
    transcript::Transcript,
    vendor::{Line, next_line},
};
use crate::supervisor::runs::Runs;

/// The lines of the program that wait for the drive: each is at most [`MAX_LINE`] bytes.
const LINES: usize = 4;

pub(super) enum Decoder {
    Claude(ClaudeDecoder),
    Codex(CodexDecoder),
}

impl Decoder {
    pub(super) fn of(program: Program) -> Self {
        match program {
            Program::ClaudeCode => Self::Claude(ClaudeDecoder::new()),
            Program::Codex => Self::Codex(CodexDecoder::new()),
        }
    }

    const fn refused_sign_in(&self) -> bool {
        match self {
            Self::Claude(decoder) => decoder.refused_sign_in(),
            Self::Codex(decoder) => decoder.refused_sign_in(),
        }
    }

    fn read(&mut self, line: &[u8]) -> Vec<DriveEvent> {
        match self {
            Self::Claude(decoder) => decoder.read(line),
            Self::Codex(decoder) => decoder.read(line),
        }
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

/// Reads the lines of `output` into `lines` until it ends, a line is over its bound, or the drive
/// stops listening.
pub(super) fn read_lines(
    output: ChildStdout,
) -> (mpsc::Receiver<io::Result<Line>>, JoinHandle<()>) {
    let (sender, lines) = mpsc::channel(LINES);
    let reading = tokio::spawn(async move {
        let mut output = BufReader::new(output);
        loop {
            let line = next_line(&mut output, MAX_LINE).await;
            let last = !matches!(line, Ok(Line::Whole(_)));
            if sender.send(line).await.is_err() || last {
                break;
            }
        }
    });
    (lines, reading)
}

/// The talk with one program: its pipes, its turn, its thread and, for a session, its control.
pub(super) struct Talk<'run> {
    pub run: Uuid,
    pub input: ChildStdin,
    pub lines: mpsc::Receiver<io::Result<Line>>,
    pub decoder: Decoder,
    pub conversation: Conversation,
    pub transcript: Transcript,
    pub prompt: &'run drive::Prompt,
    pub record: &'run Mutex<Runs>,
    pub outbound: &'run mpsc::Sender<FromRunner>,
    /// The control of a person: `Some` for a session only.
    pub control: Option<Control>,
    /// The program of a test of an account (THR-347); `None` for each other run.
    pub check: Option<Program>,
}

impl Talk<'_> {
    fn record(&self) -> std::sync::MutexGuard<'_, Runs> {
        self.record.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) async fn write(&mut self, lines: Vec<String>) -> Result<(), Ending> {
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
        if self.check.is_some() {
            return Ok(());
        }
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

    /// The next whole line of the program; the end of its output, a line over its bound or a
    /// fault of the read ends the run.
    pub(super) async fn next(&mut self) -> Result<Vec<u8>, Ending> {
        match self.lines.recv().await {
            Some(Ok(Line::Whole(line))) => Ok(line),
            _ => Err(failed("step_failed")),
        }
    }

    /// The turn of a run of a bot, from the first lines to its end.
    pub(super) async fn turn(&mut self, opening: Vec<String>) -> Ending {
        if let Err(ending) = self.write(opening).await {
            return ending;
        }
        loop {
            let line = match self.next().await {
                Ok(line) => line,
                Err(ending) => return ending,
            };
            if let Some(ending) = self.heard(&line).await {
                return ending;
            }
        }
    }

    /// The events of one line: each is answered and sent; the end of the turn comes after the
    /// last event of its line, so the thread holds the state that the line ended with. A session
    /// goes on after the end of a turn; a refused step ends it, and so does a refused sign-in: a
    /// session keeps the sign-in that it started with, so no later turn can pass (THR-345).
    pub(super) async fn heard(&mut self, line: &[u8]) -> Option<Ending> {
        let mut finished = None;
        for event in self.decoder.read(line) {
            let (lines, finish) = self.conversation.heard(&event, self.prompt);
            if let Err(ending) = self.write(lines).await {
                return Some(ending);
            }
            let declined = match (&mut self.control, self.check, &event) {
                (Some(control), ..) => control.heard(&event),
                (None, Some(program), DriveEvent::Request(request)) => {
                    declined(program, request, "This is a test of the account")
                }
                _ => Vec::new(),
            };
            if let Err(ending) = self.write(declined).await {
                return Some(ending);
            }
            if let Err(ending) = self.send(event).await {
                return Some(ending);
            }
            finished = finished.or(finish);
        }
        match finished {
            Some(Finish::Turn(TurnOutcome::Failed)) if self.decoder.refused_sign_in() => {
                Some(failed("sign_in_refused"))
            }
            Some(Finish::Turn(_)) if self.control.is_some() => None,
            other => other.map(ending_of),
        }
    }

    /// The last entry of the thread: the state `stopped`.
    pub(super) async fn close(&mut self) {
        if self.check.is_some() {
            return;
        }
        let acked = self.record().acked(self.run);
        if let Ok(events) = self.transcript.ended(acked, Utc::now()) {
            self.record().sent(self.run, events.sequence);
            drop(self.outbound.send(FromRunner::Events(events)).await);
        }
    }
}
