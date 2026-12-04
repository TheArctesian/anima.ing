//! Person-side terminal use. Worktree selection is bound by the runner, not a client path.

use agent_threads::control::{Outcome, terminal};
use terminal::{Action, Outcome as TerminalOutcome};

use super::super::Runner;

impl Runner {
    pub(super) fn local_terminal_call(&mut self, action: Action) -> Outcome {
        let terminal = match action {
            Action::Open { thread, rows, cols } if fits(rows, cols) => {
                let folder = self
                    .threads
                    .get(&thread)
                    .filter(|stored| stored.row.lineage.is_none())
                    .and_then(|stored| self.git.terminal_folder(thread, &stored.row.folder));
                if let Some((folder, identity)) = folder {
                    self.terminals
                        .open((thread, &folder, identity), (rows, cols), &self.env)
                } else {
                    refused("Open a thread with a registered local worktree.")
                }
            }
            Action::Read { thread, after } => self.terminals.read(thread, after),
            Action::Write { thread, bytes } => self.terminals.write(thread, bytes),
            Action::Resize { thread, rows, cols } if fits(rows, cols) => {
                self.terminals.resize(thread, rows, cols)
            }
            Action::Close { thread } => {
                self.terminals.close(thread);
                TerminalOutcome::Ready
            }
            Action::Open { .. } | Action::Resize { .. } => {
                refused("The terminal dimensions are out of range.")
            }
        };
        Outcome::LocalTerminal { terminal }
    }
}

fn fits(rows: u16, cols: u16) -> bool {
    (1..=500).contains(&rows) && (1..=500).contains(&cols)
}

fn refused(words: &str) -> TerminalOutcome {
    TerminalOutcome::Refused {
        words: words.into(),
    }
}
