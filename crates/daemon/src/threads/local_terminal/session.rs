//! A single PTY and its bounded output, independent of the thread's terminal list.

use std::collections::VecDeque;
use std::io;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use agent_threads::control::terminal::{MAX_READ, Outcome};
use tokio::sync::mpsc;
use uuid::Uuid;

use super::lifecycle::{StopReason, StopSignal};
use super::{
    FolderId, OpenTerminal, ScriptCompletion, TerminalKey, launch, missing, refused, worker,
};

const KEPT: usize = 256 * 1024;

#[derive(Debug)]
pub(super) struct Session {
    pub(super) root: PathBuf,
    pub(super) identity: FolderId,
    pub(super) repository: Option<String>,
    output: Arc<Mutex<Output>>,
    input: mpsc::Sender<Control>,
    close: Arc<StopSignal>,
    pub(super) script_revision: Option<Uuid>,
    revocation: Option<tokio::task::JoinHandle<()>>,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.request_close(StopReason::Lost);
    }
}

#[derive(Debug, Default)]
pub(super) struct Output {
    bytes: VecDeque<u8>,
    first: u64,
    pub(super) ended: bool,
}

pub(super) enum Control {
    Write(Vec<u8>),
    Resize(u16, u16),
}

impl Session {
    pub(super) fn send(&self, command: Control, attach_after_exit: bool) -> Outcome {
        match self.input.try_send(command) {
            Ok(()) => Outcome::Ready,
            Err(mpsc::error::TrySendError::Full(_)) => {
                refused("The terminal input is full. Try again.")
            }
            Err(mpsc::error::TrySendError::Closed(_)) if attach_after_exit => Outcome::Ready,
            Err(mpsc::error::TrySendError::Closed(_)) => missing(),
        }
    }

    pub(super) fn request_close(&self, reason: StopReason) {
        self.close.request(reason);
        if let Some(revocation) = &self.revocation {
            revocation.abort();
        }
    }

    pub(super) fn running(&self) -> bool {
        !self.closed() && !self.input.is_closed()
    }

    pub(super) fn closed(&self) -> bool {
        self.close.stopped()
    }

    pub(super) fn stopped(&self) -> bool {
        self.input.is_closed()
    }

    pub(super) async fn wait_closed(&self) {
        self.input.closed().await;
    }

    pub(super) fn read(&self, after: u64) -> Outcome {
        self.output
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .read(after)
    }

    pub(super) fn listed(&self) -> bool {
        !self.closed() && (self.script_revision.is_some() || !self.input.is_closed())
    }

    pub(super) fn open(
        OpenTerminal {
            root,
            identity,
            mut registration,
            repository,
            script,
            ..
        }: OpenTerminal<'_>,
        size: (u16, u16),
        env: &[(String, String)],
        report: Option<(TerminalKey, mpsc::Sender<ScriptCompletion>)>,
    ) -> io::Result<Self> {
        let (process, master) = launch::open((root, identity), size, env, script.is_some())?;
        let output = Arc::new(Mutex::new(Output::default()));
        let close = Arc::new(StopSignal::default());
        let revocation = if script.is_some() {
            registration.take().map(|registration| {
                let close = close.clone();
                tokio::spawn(async move {
                    registration.until_revoked().await;
                    close.request(StopReason::Revoked);
                })
            })
        } else {
            None
        };
        let (input, commands) = mpsc::channel(32);
        tokio::spawn(
            worker::Worker {
                child: process,
                script: script.map(|entry| entry.draft.command.as_bytes().to_vec()),
                master,
                output: output.clone(),
                commands,
                close: close.clone(),
                registration,
                report,
            }
            .run(),
        );
        Ok(Self {
            root: root.to_owned(),
            identity,
            repository: repository.map(str::to_owned),
            output,
            input,
            close,
            script_revision: script.map(|entry| entry.revision),
            revocation,
        })
    }
}

impl Output {
    pub(super) fn append(&mut self, bytes: &[u8]) {
        self.bytes.extend(bytes);
        let over = self.bytes.len().saturating_sub(KEPT);
        self.bytes.drain(..over);
        self.first += u64::try_from(over).unwrap_or(0);
    }

    fn read(&self, after: u64) -> Outcome {
        let tail = self.first + u64::try_from(self.bytes.len()).unwrap_or(0);
        let at = after.clamp(self.first, tail);
        let offset = usize::try_from(at - self.first).unwrap_or(self.bytes.len());
        let bytes: Vec<_> = self
            .bytes
            .iter()
            .skip(offset)
            .take(MAX_READ)
            .copied()
            .collect();
        let next = at + u64::try_from(bytes.len()).unwrap_or(0);
        Outcome::Chunk {
            bytes,
            next,
            skipped: after < self.first,
            ended: self.ended && next == tail,
        }
    }
}
