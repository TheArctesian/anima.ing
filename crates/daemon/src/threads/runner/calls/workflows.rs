//! Operator-only reads and updates for worktree-bound workflows.

use std::path::PathBuf;

use agent_threads::control::Outcome;
use agent_threads::control::terminal::scripts::ScriptAction;
use agent_threads::control::terminal::{Action as TerminalAction, Outcome as TerminalOutcome};
use agent_threads::control::workflow::{Action, Outcome as WorkflowOutcome, Workflow};
use uuid::Uuid;

use crate::threads::git::run::folder::FolderId;

use super::super::{Runner, record::RecordSave, thread::Workflows};

mod execution;
pub(in super::super) use execution::WorkflowConfirmations;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Location {
    thread: Uuid,
    id: Uuid,
    folder: PathBuf,
    identity: FolderId,
}

impl Location {
    fn scope(&self) -> (&std::path::Path, FolderId) {
        (&self.folder, self.identity)
    }
}

impl Runner {
    pub(super) fn local_workflow(&mut self, action: Action) -> Outcome {
        Outcome::LocalWorkflow {
            workflow: self
                .workflow_result(action)
                .unwrap_or_else(|words| WorkflowOutcome::Refused { words }),
        }
    }

    fn workflow_result(&mut self, action: Action) -> Result<WorkflowOutcome, String> {
        let thread = action.thread();
        let stored = self
            .threads
            .get(&thread)
            .filter(|state| state.row.lineage.is_none())
            .ok_or_else(no_worktree)?;
        let (folder, identity) = self
            .git
            .terminal_folder(thread, &stored.row.folder)
            .ok_or_else(no_worktree)?;
        // List and creation need no terminal session. Other operations refresh exactly
        // one workflow before offering a next step or accepting an acknowledgement.
        if matches!(action, Action::List { .. } | Action::Create { .. }) {
            return self.change_workflows(thread, |saved| saved.apply((folder, identity), action));
        }
        let target = Location {
            thread,
            id: action.workflow().ok_or_else(no_worktree)?,
            folder,
            identity,
        };
        self.reconcile_workflow(&target)?;
        match action {
            Action::Prepare { step, .. } => self.prepare_workflow(target, step),
            Action::Run { step, session, .. } => self.run_workflow(&target, step, session),
            _ => self.change_workflows(thread, |saved| {
                saved.apply((target.folder, target.identity), action)
            }),
        }
    }

    fn read_workflow(&self, target: &Location) -> Result<&Workflow, String> {
        self.threads
            .get(&target.thread)
            .ok_or_else(no_worktree)?
            .local_workflows
            .workflow(target.scope(), target.id)
    }

    fn update_workflow(
        &mut self,
        target: &Location,
        change: impl FnOnce(&mut Workflow) -> Result<(), String>,
    ) -> Result<WorkflowOutcome, String> {
        self.change_workflows(target.thread, |saved| {
            saved.update(target.scope(), target.id, change)
        })
    }

    fn change_workflows(
        &mut self,
        thread: Uuid,
        change: impl FnOnce(&mut Workflows) -> Result<WorkflowOutcome, String>,
    ) -> Result<WorkflowOutcome, String> {
        let stored = self.threads.get_mut(&thread).ok_or_else(no_worktree)?;
        let before = stored.local_workflows.clone();
        let answer = match change(&mut stored.local_workflows) {
            Ok(answer) => answer,
            Err(error) => {
                stored.local_workflows = before;
                return Err(error);
            }
        };
        if before != stored.local_workflows {
            match self.save_record() {
                RecordSave::Synced => {}
                RecordSave::NotInstalled => {
                    if let Some(stored) = self.threads.get_mut(&thread) {
                        stored.local_workflows = before;
                    }
                    return Err("The runner could not save this workflow.".into());
                }
                RecordSave::Unsynced => return Err(
                    "The workflow save could not be confirmed. Read it again before continuing."
                        .into(),
                ),
            }
        }
        Ok(answer)
    }

    fn script_for_workflow(
        &mut self,
        target: &Location,
        action: ScriptAction,
    ) -> Result<TerminalOutcome, String> {
        match self.local_terminal_call(TerminalAction::ProjectScripts {
            thread: target.thread,
            worktree: target.folder.clone(),
            action,
        }) {
            Outcome::LocalTerminal {
                terminal: TerminalOutcome::Refused { words },
            } => Err(words),
            Outcome::LocalTerminal { terminal } => Ok(terminal),
            _ => Err("The registered project script did not return a terminal response.".into()),
        }
    }
}

fn no_worktree() -> String {
    "Open a thread with a registered local worktree.".into()
}
