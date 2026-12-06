//! A native terminal for a person, bound to the runner's registered worktree.

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;
use std::time::Duration;

use agent_threads::control::terminal::scripts::Script;
use agent_threads::control::terminal::{MAX_INPUT, Outcome};
use tokio::sync::mpsc;
use uuid::Uuid;

use super::git::run::folder::FolderId;

mod launch;
mod lifecycle;
mod registration;
mod session;
use session::{Control, Session};
mod worker;
pub use launch::helper;
pub(super) use lifecycle::ScriptCompletion;
use lifecycle::StopReason;
pub(super) use registration::Registration;

const MOST_TERMINALS: usize = 8;
const MOST_PER_THREAD: usize = 4;
const RECENTLY_ENDED: usize = 64;
const KEPT_SCRIPTS: usize = 8;
const KEPT_SCRIPTS_PER_THREAD: usize = 2;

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
    pub repository: Option<&'a str>,
    pub script: Option<&'a Script>,
}

#[derive(Debug)]
pub(super) struct Terminals {
    sessions: BTreeMap<TerminalKey, Session>,
    retired: VecDeque<TerminalKey>,
    scripts: VecDeque<(TerminalKey, Session)>,
    completed: mpsc::Receiver<ScriptCompletion>,
    results: mpsc::Sender<ScriptCompletion>,
}

impl Default for Terminals {
    fn default() -> Self {
        let (results, completed) = mpsc::channel(MOST_TERMINALS * 2);
        Self {
            sessions: BTreeMap::new(),
            retired: VecDeque::new(),
            scripts: VecDeque::new(),
            completed,
            results,
        }
    }
}

impl Terminals {
    pub fn list(&self, thread: Uuid, root: &Path, repository: Option<&str>) -> Outcome {
        Outcome::Sessions {
            sessions: self.running_named(thread, root, repository),
        }
    }

    fn running_named(&self, thread: Uuid, root: &Path, repository: Option<&str>) -> Vec<Uuid> {
        self.sessions
            .iter()
            .filter(|(key, saved)| {
                key.thread == thread
                    && saved.root == root
                    && saved.repository.as_deref() == repository
                    && saved.running()
            })
            .filter_map(|(key, _)| key.session)
            .collect()
    }

    pub fn history(&self, thread: Uuid, root: &Path) -> Outcome {
        let completed = self
            .sessions
            .iter()
            .rev()
            .chain(
                self.scripts
                    .iter()
                    .rev()
                    .map(|(key, session)| (key, session)),
            )
            .filter(|(key, saved)| {
                key.thread == thread
                    && saved.root == root
                    && saved.repository.is_none()
                    && saved.stopped()
                    && saved.listed()
            })
            .filter_map(|(key, _)| key.session)
            .take(KEPT_SCRIPTS_PER_THREAD)
            .collect();
        Outcome::SessionHistory {
            running: self.running_named(thread, root, None),
            completed,
        }
    }

    pub fn owns(&self, key: TerminalKey, root: &Path) -> bool {
        self.get(key)
            .is_some_and(|saved| saved.root == root && saved.repository.is_none())
    }

    pub fn owns_repository(&self, key: TerminalKey, repository: &str) -> bool {
        self.sessions
            .get(&key)
            .is_some_and(|saved| saved.repository.as_deref() == Some(repository))
    }

    pub fn open(
        &mut self,
        target: OpenTerminal<'_>,
        size: (u16, u16),
        env: &[(String, String)],
    ) -> Outcome {
        let OpenTerminal {
            key,
            root,
            identity,
            repository,
            script,
            ..
        } = target;
        if script.is_some() && (key.session.is_none() || target.registration.is_none()) {
            return missing();
        }
        if let Some(saved) = self.sessions.get(&key).filter(|saved| !saved.stopped()) {
            if key.session.is_some()
                && (saved.root != root
                    || saved.identity != identity
                    || saved.repository.as_deref() != repository)
            {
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
        let report = script.map(|_| (key, self.results.clone()));
        match Session::open(target, size, env, report) {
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
        for (key, saved) in self.sessions.extract_if(.., |_, saved| saved.stopped()) {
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
        self.active(key)
            .map_or_else(missing, |session| session.read(after))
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
            session.request_close(StopReason::Closed);
        }
        self.scripts.retain(|(each, _)| *each != key);
    }

    pub fn close_thread(&mut self, thread: Uuid) {
        for (key, session) in &self.sessions {
            if key.thread == thread {
                session.request_close(StopReason::Lost);
            }
        }
        self.scripts.retain(|(key, _)| key.thread != thread);
    }

    pub async fn shutdown(&mut self) {
        for session in self.sessions.values() {
            session.request_close(StopReason::Lost);
        }
        let _ = tokio::time::timeout(Duration::from_secs(4), async {
            for session in self.sessions.values() {
                session.wait_closed().await;
            }
        })
        .await;
        self.sessions.clear();
        self.retired.clear();
        self.scripts.clear();
    }

    pub async fn script_completed(&mut self) -> Option<ScriptCompletion> {
        self.completed.recv().await
    }

    pub fn script_submitted(&self, key: TerminalKey) -> bool {
        self.get(key)
            .is_some_and(|session| session.script_revision.is_some())
    }

    fn get(&self, key: TerminalKey) -> Option<&Session> {
        self.sessions.get(&key).or_else(|| {
            self.scripts
                .iter()
                .find_map(|(each, session)| (*each == key).then_some(session))
        })
    }

    fn active(&self, key: TerminalKey) -> Option<&Session> {
        self.get(key).filter(|session| !session.closed())
    }

    fn tell(&self, key: TerminalKey, command: Control) -> Outcome {
        self.active(key)
            .map_or_else(missing, |session| session.send(command, false))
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
