//! Operator-only reads and updates for the persisted local workflow state.

use agent_threads::control::Outcome;
use agent_threads::control::workflow::{Action, Outcome as WorkflowOutcome};

use super::super::{Runner, record::RecordSave};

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
            .get_mut(&thread)
            .filter(|state| state.row.lineage.is_none())
            .ok_or_else(no_worktree)?;
        let scope = self
            .git
            .terminal_folder(thread, &stored.row.folder)
            .ok_or_else(no_worktree)?;
        let before = stored.local_workflows.clone();
        let answer = stored.local_workflows.apply(scope, action)?;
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
}

fn no_worktree() -> String {
    "Open a thread with a registered local worktree.".into()
}
