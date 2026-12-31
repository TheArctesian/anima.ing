//! The starts that wait for an answer: the version of their copy or their worktree.

use std::{collections::BTreeMap, path::PathBuf};

use uuid::Uuid;

use super::super::{silence::Answers, socket::Caller};
use super::{NewThread, WorktreeMade};

/// The starts whose copy is being asked for its version (TH97).
pub(in crate::threads::runner) struct Asks {
    pub sender: tokio::sync::mpsc::Sender<(u64, Answers)>,
    pub receiver: Option<tokio::sync::mpsc::Receiver<(u64, Answers)>>,
    pub(super) open: BTreeMap<u64, Asking>,
    pub(super) next: u64,
    /// The starts whose worktree is being made, by the ID of their thread (TH116).
    pub(super) making: BTreeMap<Uuid, Asking>,
    pub(super) worktrees: tokio::sync::mpsc::Sender<WorktreeMade>,
    pub made: Option<tokio::sync::mpsc::Receiver<WorktreeMade>>,
}

impl Asks {
    /// Whether the worktree of the start of `thread` is being made.
    pub(in crate::threads::runner) fn making(&self, thread: Uuid) -> bool {
        self.making.contains_key(&thread)
    }

    /// Calls off each start that a thread of `ends` asked for. It keeps its place until its answer
    /// comes, because other starts can wait for the same copy.
    pub(in crate::threads::runner) fn call_off(&mut self, ends: impl Fn(Uuid) -> bool) {
        for asking in self.open.values_mut().chain(self.making.values_mut()) {
            asking.called_off |= asking.new.tree.parent.is_some_and(&ends);
        }
    }
}

impl Default for Asks {
    fn default() -> Self {
        let (sender, receiver) = tokio::sync::mpsc::channel(16);
        let (worktrees, made) = tokio::sync::mpsc::channel(16);
        Self {
            sender,
            receiver: Some(receiver),
            open: BTreeMap::new(),
            next: 0,
            making: BTreeMap::new(),
            worktrees,
            made: Some(made),
        }
    }
}

/// A start that waits for the answer of its copy.
pub(super) struct Asking {
    pub(super) new: NewThread,
    pub(super) back: Caller,
    pub(super) path: PathBuf,
    pub(super) copies: Vec<PathBuf>,
    /// The thread, when it was decided before the start: its worktree is made first.
    pub(super) id: Option<Uuid>,
    /// The thread that asked for it ended with its tree (WKS-058): it does not start.
    pub(super) called_off: bool,
}
