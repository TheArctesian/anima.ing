//! Local workflow state pinned to the worktree identity of its registration.

use std::path::PathBuf;

use agent_threads::control::workflow::{Action, Outcome, Workflow};
use serde::{Deserialize, Serialize};

use crate::threads::git::run::folder::FolderId;

const MOST: usize = 8;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(in super::super::super) struct Workflows(Vec<Scoped>);

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Scoped {
    folder: PathBuf,
    identity: FolderId,
    state: Workflow,
}

impl Workflows {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn recovering(&mut self) {
        for saved in &mut self.0 {
            saved.state.recovering();
        }
    }

    pub(in super::super::super) fn apply(
        &mut self,
        (folder, identity): (PathBuf, FolderId),
        action: Action,
    ) -> Result<Outcome, String> {
        let matches = |saved: &Scoped| saved.folder == folder && saved.identity == identity;
        let Some(id) = action.workflow() else {
            let workflows = self
                .0
                .iter()
                .filter(|saved| matches(saved))
                .map(|saved| saved.state.clone())
                .collect();
            return Ok(Outcome::Listed { workflows });
        };
        if let Some(saved) = self.0.iter_mut().find(|saved| saved.state.id == id) {
            if !matches(saved) {
                return Err("The workflow belongs to an earlier worktree registration.".into());
            }
            saved.apply(action)?;
            return Ok(Outcome::Saved {
                state: saved.state.clone(),
            });
        }
        let Action::Create { name, steps, .. } = action else {
            return Err("This thread has no workflow with that ID.".into());
        };
        if self.0.len() >= MOST {
            return Err("This thread already has eight saved workflows.".into());
        }
        let state = Workflow::new(id, &name, steps).map_err(|error| error.to_string())?;
        self.0.push(Scoped {
            folder,
            identity,
            state: state.clone(),
        });
        Ok(Outcome::Saved { state })
    }
}

impl Scoped {
    fn apply(&mut self, action: Action) -> Result<(), String> {
        match action {
            Action::Read { .. } => Ok(()),
            Action::List { .. } => {
                Err("List the worktree’s workflows without choosing one.".into())
            }
            Action::Acknowledge { step, attempt, .. } => self
                .state
                .acknowledge(step, attempt)
                .map_err(|error| error.to_string()),
            Action::Create {
                id, name, steps, ..
            } => {
                let requested =
                    Workflow::new(id, &name, steps).map_err(|error| error.to_string())?;
                if self.state.name == requested.name
                    && self
                        .state
                        .steps()
                        .iter()
                        .map(|step| &step.draft)
                        .eq(requested.steps().iter().map(|step| &step.draft))
                {
                    Ok(())
                } else {
                    Err("That workflow ID already holds a different draft.".into())
                }
            }
        }
    }
}
