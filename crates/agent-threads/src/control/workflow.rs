//! Named and ordered local workflow steps bound to reviewed project-script revisions.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::listing::checked_title;
use super::terminal::scripts::Script;

const MOST_STEPS: usize = 8;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct StepDraft {
    pub name: String,
    pub script: Uuid,
    pub revision: Uuid,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Step {
    pub id: Uuid,
    pub draft: StepDraft,
    pub state: StepState,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StepResult {
    Passed,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum StepState {
    Pending,
    Reserved {
        attempt: Uuid,
    },
    Reported {
        attempt: Uuid,
        result: StepResult,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        exit_code: Option<i32>,
    },
    EffectsUnconfirmed {
        attempt: Uuid,
        acknowledged: bool,
    },
}

impl StepState {
    const fn attempt(self) -> Option<Uuid> {
        match self {
            Self::Pending => None,
            Self::Reserved { attempt }
            | Self::Reported { attempt, .. }
            | Self::EffectsUnconfirmed { attempt, .. } => Some(attempt),
        }
    }

    const fn permits_next(self) -> bool {
        matches!(
            self,
            Self::Reported {
                result: StepResult::Passed,
                ..
            } | Self::EffectsUnconfirmed {
                acknowledged: true,
                ..
            }
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Workflow {
    pub id: Uuid,
    pub name: String,
    steps: Vec<Step>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum WorkflowError {
    #[error("The workflow needs a name and one to eight named project script revisions.")]
    InvalidDefinition,
    #[error("The next workflow step is unavailable.")]
    CannotReserve,
    #[error("That workflow attempt is no longer waiting for this decision.")]
    AttemptChanged,
}

impl Workflow {
    /// Creates named steps whose IDs continue to identify them when the workflow is reopened.
    ///
    /// # Errors
    /// A title, step count or project-script revision is invalid.
    pub fn new(id: Uuid, name: &str, drafts: Vec<StepDraft>) -> Result<Self, WorkflowError> {
        let invalid = WorkflowError::InvalidDefinition;
        let name = checked_title(name).map_err(|_| invalid)?;
        if id.is_nil() || drafts.is_empty() || drafts.len() > MOST_STEPS {
            return Err(invalid);
        }
        let steps = drafts
            .into_iter()
            .map(|mut draft| {
                if draft.script.is_nil() || draft.revision.is_nil() {
                    return Err(invalid);
                }
                draft.name = checked_title(&draft.name).map_err(|_| invalid)?;
                Ok(Step {
                    id: Uuid::now_v7(),
                    draft,
                    state: StepState::Pending,
                })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { id, name, steps })
    }

    #[must_use]
    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    #[must_use]
    pub fn next_pending(&self) -> Option<&Step> {
        self.steps
            .get(self.first_unsettled()?)
            .filter(|step| step.state == StepState::Pending)
    }

    fn first_unsettled(&self) -> Option<usize> {
        self.steps
            .iter()
            .position(|step| !step.state.permits_next())
    }

    /// Reserves the next step for the terminal session that the operator reviewed.
    /// The owner writes this state before any effect can begin.
    ///
    /// # Errors
    /// The expected step is gone, blocked by an earlier result, or the attempt was used before.
    pub fn reserve(&mut self, step: Uuid, attempt: Uuid) -> Result<(), WorkflowError> {
        let refused = WorkflowError::CannotReserve;
        if attempt.is_nil()
            || self
                .steps
                .iter()
                .any(|step| step.state.attempt() == Some(attempt))
        {
            return Err(refused);
        }
        let index = self.first_unsettled().ok_or(refused)?;
        let next = &mut self.steps[index];
        if next.id != step || next.state != StepState::Pending {
            return Err(refused);
        }
        next.state = StepState::Reserved { attempt };
        Ok(())
    }

    /// Records that the exact attempt has no confirmed terminal outcome.
    /// # Errors
    /// The step or attempt is unknown, or its result has already been observed.
    pub fn uncertain(&mut self, step: Uuid, attempt: Uuid) -> Result<(), WorkflowError> {
        let item = self.attempt(step, attempt)?;
        match item.state {
            StepState::Reserved { .. } => {
                item.state = StepState::EffectsUnconfirmed {
                    attempt,
                    acknowledged: false,
                };
            }
            StepState::EffectsUnconfirmed { .. } => {}
            _ => return Err(WorkflowError::AttemptChanged),
        }
        Ok(())
    }

    /// Reconciliation of the persisted state after the runner changes process.
    pub fn recovering(&mut self) {
        for step in &mut self.steps {
            if let StepState::Reserved { attempt } = step.state {
                step.state = StepState::EffectsUnconfirmed {
                    attempt,
                    acknowledged: false,
                };
            }
        }
    }

    /// Accepts a terminal's exact recorded result for this attempt, including late evidence.
    ///
    /// # Errors
    /// The step or attempt is unknown, or it already has a conflicting result.
    pub fn observe(
        &mut self,
        step: Uuid,
        attempt: Uuid,
        exit_code: i32,
    ) -> Result<(), WorkflowError> {
        let item = self.attempt(step, attempt)?;
        let result = if exit_code == 0 {
            StepResult::Passed
        } else {
            StepResult::Failed
        };
        let observed = StepState::Reported {
            attempt,
            result,
            exit_code: Some(exit_code),
        };
        if item.state == observed {
            return Ok(());
        }
        if matches!(item.state, StepState::Reported { .. }) {
            return Err(WorkflowError::AttemptChanged);
        }
        item.state = observed;
        Ok(())
    }

    /// An operator can continue to the following step while the previous effects stay unknown.
    ///
    /// # Errors
    /// The selected attempt is unknown or now has a reported result.
    pub fn acknowledge(&mut self, step: Uuid, attempt: Uuid) -> Result<(), WorkflowError> {
        let item = self.attempt(step, attempt)?;
        if !matches!(item.state, StepState::EffectsUnconfirmed { .. }) {
            return Err(WorkflowError::AttemptChanged);
        }
        item.state = StepState::EffectsUnconfirmed {
            attempt,
            acknowledged: true,
        };
        Ok(())
    }

    fn attempt(&mut self, id: Uuid, attempt: Uuid) -> Result<&mut Step, WorkflowError> {
        self.steps
            .iter_mut()
            .find(|step| step.id == id && step.state.attempt() == Some(attempt))
            .ok_or(WorkflowError::AttemptChanged)
    }
}

#[cfg(test)]
mod tests;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    List {
        thread: Uuid,
    },
    Create {
        id: Uuid,
        thread: Uuid,
        name: String,
        steps: Vec<StepDraft>,
    },
    Read {
        id: Uuid,
        thread: Uuid,
    },
    Prepare {
        id: Uuid,
        thread: Uuid,
        step: Uuid,
    },
    Run {
        id: Uuid,
        thread: Uuid,
        step: Uuid,
        session: Uuid,
    },
    Acknowledge {
        id: Uuid,
        thread: Uuid,
        step: Uuid,
        attempt: Uuid,
    },
}

impl Action {
    #[must_use]
    pub const fn thread(&self) -> Uuid {
        match *self {
            Self::List { thread }
            | Self::Create { thread, .. }
            | Self::Read { thread, .. }
            | Self::Prepare { thread, .. }
            | Self::Run { thread, .. }
            | Self::Acknowledge { thread, .. } => thread,
        }
    }

    #[must_use]
    pub const fn workflow(&self) -> Option<Uuid> {
        match *self {
            Self::List { .. } => None,
            Self::Create { id, .. }
            | Self::Read { id, .. }
            | Self::Prepare { id, .. }
            | Self::Run { id, .. }
            | Self::Acknowledge { id, .. } => Some(id),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Outcome {
    Listed {
        workflows: Vec<Workflow>,
    },
    Saved {
        state: Workflow,
    },
    Prepared {
        step: Uuid,
        session: Uuid,
        script: Script,
    },
    Refused {
        words: String,
    },
}
