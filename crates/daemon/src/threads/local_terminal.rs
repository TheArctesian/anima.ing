//! A native terminal for a person, bound to the runner's registered worktree.

use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent_threads::control::terminal::{MAX_INPUT, MAX_READ, Outcome};
use tokio::sync::mpsc;
use uuid::Uuid;

use super::git::run::folder::FolderId;

mod launch;
mod worker;
pub use launch::helper;

const MOST_TERMINALS: usize = 8;
const KEPT: usize = 256 * 1024;

#[derive(Debug, Default)]
pub(super) struct Terminals(BTreeMap<Uuid, Session>);

#[derive(Debug)]
struct Session {
    output: Arc<Mutex<Output>>,
    input: mpsc::Sender<Control>,
    close: Arc<AtomicBool>,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.close.store(true, Ordering::Relaxed);
    }
}

#[derive(Debug, Default)]
struct Output {
    bytes: VecDeque<u8>,
    first: u64,
    ended: bool,
}

enum Control {
    Write(Vec<u8>),
    Resize(u16, u16),
}

impl Terminals {
    pub fn open(
        &mut self,
        (thread, folder, identity): (Uuid, &Path, FolderId),
        size: (u16, u16),
        env: &[(String, String)],
    ) -> Outcome {
        if let Some(saved) = self.0.get(&thread).filter(|saved| !saved.input.is_closed()) {
            if saved.close.load(Ordering::Relaxed) {
                return refused("The previous terminal is closing. Try again in a moment.");
            }
            return self.resize(thread, size.0, size.1);
        }
        self.0.retain(|_, saved| !saved.input.is_closed());
        if self.0.len() >= MOST_TERMINALS {
            return refused("Close another terminal before opening this one.");
        }
        match Session::open((folder, identity), size, env) {
            Ok(session) => {
                self.0.insert(thread, session);
                Outcome::Ready
            }
            Err(error) => {
                tracing::warn!(%error, "could not open the local worktree terminal");
                refused("Anima could not open the workspace terminal.")
            }
        }
    }

    pub fn read(&self, thread: Uuid, after: u64) -> Outcome {
        self.active(thread).map_or_else(missing, |session| {
            session
                .output
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .read(after)
        })
    }

    pub fn write(&self, thread: Uuid, bytes: Vec<u8>) -> Outcome {
        if bytes.len() > MAX_INPUT {
            return refused("This terminal input exceeds the write limit.");
        }
        self.tell(thread, Control::Write(bytes))
    }

    pub fn resize(&self, thread: Uuid, rows: u16, cols: u16) -> Outcome {
        self.tell(thread, Control::Resize(rows, cols))
    }

    pub fn close(&mut self, thread: Uuid) {
        if let Some(session) = self.0.get(&thread) {
            session.close.store(true, Ordering::Relaxed);
        }
    }

    pub async fn shutdown(&mut self) {
        for session in self.0.values() {
            session.close.store(true, Ordering::Relaxed);
        }
        let _ = tokio::time::timeout(Duration::from_secs(4), async {
            for session in self.0.values() {
                session.input.closed().await;
            }
        })
        .await;
        self.0.clear();
    }

    fn active(&self, thread: Uuid) -> Option<&Session> {
        self.0
            .get(&thread)
            .filter(|session| !session.close.load(Ordering::Relaxed))
    }

    fn tell(&self, thread: Uuid, command: Control) -> Outcome {
        self.active(thread)
            .map_or_else(missing, |session| match session.input.try_send(command) {
                Ok(()) => Outcome::Ready,
                Err(mpsc::error::TrySendError::Full(_)) => {
                    refused("The terminal input is full. Try again.")
                }
                Err(mpsc::error::TrySendError::Closed(_)) => missing(),
            })
    }
}

impl Session {
    fn open(
        folder: (&Path, FolderId),
        size: (u16, u16),
        env: &[(String, String)],
    ) -> io::Result<Self> {
        let (process, master) = launch::open(folder, size, env)?;
        let output = Arc::new(Mutex::new(Output::default()));
        let close = Arc::new(AtomicBool::new(false));
        let (input, commands) = mpsc::channel(32);
        tokio::spawn(
            worker::Worker {
                child: process,
                master,
                output: output.clone(),
                commands,
                close: close.clone(),
            }
            .run(),
        );
        Ok(Self {
            output,
            input,
            close,
        })
    }
}

impl Output {
    fn append(&mut self, bytes: &[u8]) {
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

fn missing() -> Outcome {
    refused("This workspace terminal is closed.")
}

fn refused(words: &str) -> Outcome {
    Outcome::Refused {
        words: words.into(),
    }
}
