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

    /// Whether a start that waits has the prompt of the stopped `thread`.
    pub(in crate::threads::runner) fn sends_again(&self, thread: Uuid) -> bool {
        let waiting = self.open.values().chain(self.making.values());
        waiting
            .filter_map(|asking| asking.new.again.as_ref())
            .any(|again| again.thread == thread)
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

#[cfg(test)]
mod tests {
    use agent_threads::control::Action;
    use agent_threads::drive::{Mode, Program};

    use super::*;
    use crate::threads::runner::socket;

    fn asking(parent: Option<Uuid>) -> Asking {
        let mut new = NewThread::of(Action::Start {
            provider_address: None,
            program: Program::Codex,
            folder: PathBuf::from("/w"),
            mode: Mode::Ask,
            model: None,
            effort: None,
            speed: None,
            prompt: "go".to_owned(),
            program_path: None,
            draft: None,
            attachments: Vec::new(),
            worktree: false,
            base: None,
            profile: None,
        })
        .expect("a start");
        new.tree.parent = parent;
        Asking {
            new,
            back: socket::internal_caller().0,
            path: PathBuf::from("/w/codex"),
            copies: Vec::new(),
            id: None,
            called_off: false,
        }
    }

    #[test]
    fn wks_058_only_a_start_that_a_thread_of_the_tree_asked_for_is_called_off() {
        let (ending, other) = (Uuid::from_u128(1), Uuid::from_u128(2));
        let mut asks = Asks::default();
        for (id, parent) in [(0, Some(ending)), (1, Some(other)), (2, None)] {
            asks.open.insert(id, asking(parent));
        }
        asks.making.insert(Uuid::nil(), asking(Some(ending)));
        asks.call_off(|parent| parent == ending);
        let open: Vec<bool> = asks.open.values().map(|start| start.called_off).collect();
        assert_eq!(open, [true, false, false]);
        assert!(asks.making[&Uuid::nil()].called_off, "its worktree is made");
    }
}
