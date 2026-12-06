//! Person-side terminal use. The runner binds each terminal to the registered worktree.

use std::path::{Path, PathBuf};

use agent_threads::control::Outcome;
use agent_threads::control::terminal::scripts::ScriptAction;
use agent_threads::control::terminal::{Action, Outcome as TerminalOutcome, SessionAction};
use uuid::Uuid;

use crate::threads::{
    git::run::folder::FolderId,
    local_terminal::{OpenTerminal, TerminalKey},
};

use super::super::Runner;

mod repositories;
mod scripts;

impl Runner {
    pub(super) fn local_terminal_call(&mut self, action: Action) -> Outcome {
        let thread = action.thread();
        let key = TerminalKey {
            thread,
            session: None,
        };
        let terminal = match action {
            Action::ListSessions { .. } => self
                .registered_terminal_root(thread)
                .map_or_else(no_worktree, |root| self.terminals.list(thread, root, None)),
            Action::ListSessionHistory { .. } => self
                .registered_terminal_root(thread)
                .map_or_else(no_worktree, |root| self.terminals.history(thread, root)),
            Action::Session {
                session, command, ..
            } => self.named_terminal(thread, session, command),
            Action::Repository {
                repository,
                terminal,
                ..
            } => self.repository_terminal(thread, &repository, terminal),
            Action::ProjectScripts {
                worktree,
                action: ScriptAction::Status { session },
                ..
            } => self.project_script_status(thread, &worktree, session),
            Action::ProjectScripts {
                worktree, action, ..
            } => self.project_script_call(thread, &worktree, action),
            Action::Open { rows, cols, .. } => self.open_terminal(key, (rows, cols)),
            Action::Read { after, .. } => self.terminal_command(key, SessionAction::Read { after }),
            Action::Write { bytes, .. } => {
                self.terminal_command(key, SessionAction::Write { bytes })
            }
            Action::Resize { rows, cols, .. } => {
                self.terminal_command(key, SessionAction::Resize { rows, cols })
            }
            Action::Close { .. } => self.terminal_command(key, SessionAction::Close),
        };
        Outcome::LocalTerminal { terminal }
    }

    fn terminal_folder(&self, thread: Uuid) -> Option<(PathBuf, FolderId)> {
        let stored = self
            .threads
            .get(&thread)
            .filter(|saved| saved.row.lineage.is_none())?;
        self.git.terminal_folder(thread, &stored.row.folder)
    }

    fn registered_terminal_root(&self, thread: Uuid) -> Option<&Path> {
        let row = &self.threads.get(&thread)?.row;
        (row.local_terminal_capable && row.lineage.is_none()).then_some(row.folder.as_path())
    }

    fn open_terminal(&mut self, key: TerminalKey, size: (u16, u16)) -> TerminalOutcome {
        if !fits(size.0, size.1) {
            return size_refused();
        }
        let Some((folder, identity)) = self.terminal_folder(key.thread) else {
            return no_worktree();
        };
        self.open_terminal_at(key, size, (folder, identity), None)
    }

    fn open_terminal_at(
        &mut self,
        key: TerminalKey,
        size: (u16, u16),
        (folder, identity): (PathBuf, FolderId),
        repository: Option<&str>,
    ) -> TerminalOutcome {
        let registration = if key.session.is_some() {
            let Some(registration) = self
                .git
                .terminal_registration(key.thread, &folder, identity)
            else {
                return no_worktree();
            };
            if FolderId::of(&folder) != Some(identity) {
                return no_worktree();
            }
            Some(registration)
        } else {
            None
        };
        self.terminals.open(
            OpenTerminal {
                key,
                root: &folder,
                identity,
                registration,
                repository,
                script: None,
            },
            size,
            &self.env,
        )
    }

    fn named_terminal(
        &mut self,
        thread: Uuid,
        session: Uuid,
        command: SessionAction,
    ) -> TerminalOutcome {
        if session.is_nil() {
            return refused("This terminal session ID is invalid.");
        }
        let Some(root) = self.registered_terminal_root(thread) else {
            return no_worktree();
        };
        let key = TerminalKey {
            thread,
            session: Some(session),
        };
        if !matches!(command, SessionAction::Open { .. }) && !self.terminals.owns(key, root) {
            return refused("This workspace terminal is closed.");
        }
        self.terminal_command(key, command)
    }

    fn terminal_command(&mut self, key: TerminalKey, command: SessionAction) -> TerminalOutcome {
        match command {
            SessionAction::Open { rows, cols } => self.open_terminal(key, (rows, cols)),
            SessionAction::Read { after } => self.terminals.read(key, after),
            SessionAction::Write { bytes } => self.terminals.write(key, bytes),
            SessionAction::Attach { rows, cols } if fits(rows, cols) => {
                self.terminals.attach(key, rows, cols)
            }
            SessionAction::Resize { rows, cols } if fits(rows, cols) => {
                self.terminals.resize(key, rows, cols)
            }
            SessionAction::Attach { .. } | SessionAction::Resize { .. } => size_refused(),
            SessionAction::Close => {
                self.terminals.close(key);
                TerminalOutcome::Ready
            }
        }
    }
}

fn fits(rows: u16, cols: u16) -> bool {
    (1..=500).contains(&rows) && (1..=500).contains(&cols)
}

fn no_worktree() -> TerminalOutcome {
    refused("Open a thread with a registered local worktree.")
}

fn size_refused() -> TerminalOutcome {
    refused("The terminal dimensions are out of range.")
}

fn refused(words: &str) -> TerminalOutcome {
    TerminalOutcome::Refused {
        words: words.into(),
    }
}
