//! A native terminal for a person, bound to the runner's registered worktree.

use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use agent_threads::control::terminal::scripts::Script;
use agent_threads::control::terminal::{MAX_INPUT, MAX_READ, Outcome};
use tokio::sync::mpsc;
use uuid::Uuid;

use super::git::run::folder::FolderId;

mod launch;
mod registration;
mod worker;
pub use launch::helper;
pub(super) use registration::Registration;

const MOST_TERMINALS: usize = 8;
const MOST_PER_THREAD: usize = 4;
const RECENTLY_ENDED: usize = 64;
const KEPT_SCRIPTS: usize = 8;
const KEPT_SCRIPTS_PER_THREAD: usize = 2;
const KEPT: usize = 256 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct TerminalKey {
    pub thread: Uuid,
    pub session: Option<Uuid>,
}

pub(super) struct OpenTerminal<'a> {
    pub key: TerminalKey,
    pub root: &'a Path,
    pub identity: FolderId,
    pub registration: Option<Registration>,
}

#[derive(Debug, Default)]
pub(super) struct Terminals {
    sessions: BTreeMap<TerminalKey, Session>,
    retired: VecDeque<TerminalKey>,
    scripts: VecDeque<(TerminalKey, Session)>,
}

#[derive(Debug)]
struct Session {
    root: PathBuf,
    identity: FolderId,
    output: Arc<Mutex<Output>>,
    input: mpsc::Sender<Control>,
    close: Arc<AtomicBool>,
    script_revision: Option<Uuid>,
    revocation: Option<tokio::task::JoinHandle<()>>,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.request_close();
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
    pub fn list(&self, thread: Uuid, root: &Path) -> Outcome {
        let sessions = self
            .sessions
            .iter()
            .chain(self.scripts.iter().map(|(key, session)| (key, session)))
            .filter(|(key, saved)| key.thread == thread && saved.root == root && saved.listed())
            .filter_map(|(key, _)| key.session)
            .collect();
        Outcome::Sessions { sessions }
    }

    pub fn owns(&self, key: TerminalKey, root: &Path) -> bool {
        self.get(key).is_some_and(|saved| saved.root == root)
    }

    pub fn open(
        &mut self,
        target: OpenTerminal<'_>,
        size: (u16, u16),
        env: &[(String, String)],
    ) -> Outcome {
        self.launch(target, size, env, None)
    }

    pub fn run_script(
        &mut self,
        target: OpenTerminal<'_>,
        size: (u16, u16),
        env: &[(String, String)],
        script: &Script,
    ) -> Outcome {
        self.launch(target, size, env, Some(script))
    }

    fn launch(
        &mut self,
        OpenTerminal {
            key,
            root,
            identity,
            registration,
        }: OpenTerminal<'_>,
        size: (u16, u16),
        env: &[(String, String)],
        script: Option<&Script>,
    ) -> Outcome {
        if let Some(saved) = self
            .sessions
            .get(&key)
            .filter(|saved| !saved.input.is_closed())
        {
            if key.session.is_some() && (saved.root != root || saved.identity != identity) {
                return missing();
            }
            if saved.script_revision != script.map(|script| script.revision) {
                return refused("This terminal ID belongs to a different launch.");
            }
            if !saved.running() {
                return refused("The previous terminal is closing. Try again in a moment.");
            }
            return self.resize(key, size.0, size.1);
        }
        self.forget_stopped();
        if self.retired.contains(&key) {
            return missing();
        }
        if self.sessions.len() >= MOST_TERMINALS || self.at_thread_limit(key.thread) {
            return refused("Close another terminal before opening this one.");
        }
        match Session::open((root, identity), size, env, registration, script) {
            Ok(session) => {
                self.sessions.insert(key, session);
                Outcome::Ready
            }
            Err(error) => {
                tracing::warn!(%error, "could not open the local worktree terminal");
                refused("Anima could not open the workspace terminal.")
            }
        }
    }

    pub fn attach(&self, key: TerminalKey, rows: u16, cols: u16) -> Outcome {
        self.active(key).map_or_else(missing, |session| {
            session.send(
                Control::Resize(rows, cols),
                session.script_revision.is_some(),
            )
        })
    }

    fn forget_stopped(&mut self) {
        for (key, saved) in self
            .sessions
            .extract_if(.., |_, saved| saved.input.is_closed())
        {
            if key.session.is_some() {
                self.retired.push_back(key);
                if self.retired.len() > RECENTLY_ENDED {
                    self.retired.pop_front();
                }
            }
            if saved.script_revision.is_some() && saved.listed() {
                let matching = self
                    .scripts
                    .iter()
                    .filter(|(each, _)| each.thread == key.thread)
                    .count();
                if matching >= KEPT_SCRIPTS_PER_THREAD
                    && let Some(oldest) = self
                        .scripts
                        .iter()
                        .position(|(each, _)| each.thread == key.thread)
                {
                    self.scripts.remove(oldest);
                }
                self.scripts.push_back((key, saved));
                if self.scripts.len() > KEPT_SCRIPTS {
                    self.scripts.pop_front();
                }
            }
        }
    }

    fn at_thread_limit(&self, thread: Uuid) -> bool {
        self.sessions
            .keys()
            .filter(|key| key.thread == thread)
            .count()
            >= MOST_PER_THREAD
    }

    pub fn read(&self, key: TerminalKey, after: u64) -> Outcome {
        self.active(key).map_or_else(missing, |session| {
            session
                .output
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .read(after)
        })
    }

    pub fn write(&self, key: TerminalKey, bytes: Vec<u8>) -> Outcome {
        if bytes.len() > MAX_INPUT {
            return refused("This terminal input exceeds the write limit.");
        }
        self.tell(key, Control::Write(bytes))
    }

    pub fn resize(&self, key: TerminalKey, rows: u16, cols: u16) -> Outcome {
        self.tell(key, Control::Resize(rows, cols))
    }

    pub fn close(&mut self, key: TerminalKey) {
        if let Some(session) = self.sessions.get(&key) {
            session.request_close();
        }
        self.scripts.retain(|(each, _)| *each != key);
    }

    pub fn close_thread(&mut self, thread: Uuid) {
        for (key, session) in &self.sessions {
            if key.thread == thread {
                session.request_close();
            }
        }
        self.scripts.retain(|(key, _)| key.thread != thread);
    }

    pub async fn shutdown(&mut self) {
        for session in self.sessions.values() {
            session.request_close();
        }
        let _ = tokio::time::timeout(Duration::from_secs(4), async {
            for session in self.sessions.values() {
                session.input.closed().await;
            }
        })
        .await;
        self.sessions.clear();
        self.retired.clear();
        self.scripts.clear();
    }

    fn get(&self, key: TerminalKey) -> Option<&Session> {
        self.sessions.get(&key).or_else(|| {
            self.scripts
                .iter()
                .find_map(|(each, session)| (*each == key).then_some(session))
        })
    }

    fn active(&self, key: TerminalKey) -> Option<&Session> {
        self.get(key)
            .filter(|session| !session.close.load(Ordering::Relaxed))
    }

    fn tell(&self, key: TerminalKey, command: Control) -> Outcome {
        self.active(key)
            .map_or_else(missing, |session| session.send(command, false))
    }
}

impl Session {
    fn send(&self, command: Control, attach_after_exit: bool) -> Outcome {
        match self.input.try_send(command) {
            Ok(()) => Outcome::Ready,
            Err(mpsc::error::TrySendError::Full(_)) => {
                refused("The terminal input is full. Try again.")
            }
            Err(mpsc::error::TrySendError::Closed(_)) if attach_after_exit => Outcome::Ready,
            Err(mpsc::error::TrySendError::Closed(_)) => missing(),
        }
    }

    fn request_close(&self) {
        self.close.store(true, Ordering::Relaxed);
        if let Some(revocation) = &self.revocation {
            revocation.abort();
        }
    }

    fn running(&self) -> bool {
        !self.close.load(Ordering::Relaxed) && !self.input.is_closed()
    }

    fn listed(&self) -> bool {
        !self.close.load(Ordering::Relaxed)
            && (self.script_revision.is_some() || !self.input.is_closed())
    }

    fn open(
        folder: (&Path, FolderId),
        size: (u16, u16),
        env: &[(String, String)],
        mut registration: Option<Registration>,
        script: Option<&Script>,
    ) -> io::Result<Self> {
        let (process, master) = launch::open(folder, size, env, script.is_some())?;
        let output = Arc::new(Mutex::new(Output::default()));
        let close = Arc::new(AtomicBool::new(false));
        let revocation = if script.is_some() {
            registration.take().map(|registration| {
                let close = close.clone();
                tokio::spawn(async move {
                    registration.until_revoked().await;
                    close.store(true, Ordering::Relaxed);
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
            }
            .run(),
        );
        Ok(Self {
            root: folder.0.to_owned(),
            identity: folder.1,
            output,
            input,
            close,
            script_revision: script.map(|entry| entry.revision),
            revocation,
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
