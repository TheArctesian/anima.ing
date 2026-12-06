//! Select the registered repository at session creation and keep it for the session.

use agent_threads::control::terminal::{Outcome, RepositoryAction, SessionAction};
use uuid::Uuid;

use super::{Runner, TerminalKey, fits, no_worktree, refused, size_refused};

impl Runner {
    pub(super) fn repository_terminal(
        &mut self,
        thread: Uuid,
        repository: &str,
        terminal: RepositoryAction,
    ) -> Outcome {
        if self.registered_terminal_root(thread).is_none() {
            return no_worktree();
        }
        if let RepositoryAction::Session { session, command } = terminal {
            let key = TerminalKey {
                thread,
                session: Some(session),
            };
            return self.repository_session(key, repository, command);
        }
        self.git
            .terminal_repository(thread, repository)
            .map_or_else(no_worktree, |(folder, _)| {
                self.terminals.list(thread, &folder, Some(repository))
            })
    }

    fn repository_session(
        &mut self,
        key: TerminalKey,
        repository: &str,
        command: SessionAction,
    ) -> Outcome {
        if key.session.is_none_or(|session| session.is_nil()) {
            return refused("This terminal session ID is invalid.");
        }
        if let SessionAction::Open { rows, cols } = command {
            if !fits(rows, cols) {
                return size_refused();
            }
            let Some((folder, identity)) = self.git.terminal_repository(key.thread, repository)
            else {
                return no_worktree();
            };
            return self.open_terminal_at(key, (rows, cols), (folder, identity, Some(repository)));
        }
        if !self.terminals.owns_repository(key, repository) {
            return refused("This terminal is closed or belongs to another repository.");
        }
        self.terminal_command(key, command)
    }
}
