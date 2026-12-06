use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use agent_threads::control::terminal::scripts::{ScriptAction, ScriptRunStatus};
use agent_threads::control::workflow::{StepState, WorkflowError};

use super::{Location, Runner, TerminalOutcome, Uuid, WorkflowOutcome};

const MAX_CONFIRMATIONS: usize = 32;
const CONFIRMATION_TIME: Duration = Duration::from_mins(5);

#[derive(Debug)]
struct Confirmation {
    target: Location,
    step: Uuid,
    revision: u32,
    expires: Instant,
}

#[derive(Debug, Default)]
pub(in super::super::super) struct WorkflowConfirmations(BTreeMap<Uuid, Confirmation>);

impl WorkflowConfirmations {
    fn room(&mut self) -> bool {
        let now = Instant::now();
        self.0.retain(|_, confirmation| confirmation.expires > now);
        self.0.len() < MAX_CONFIRMATIONS
    }

    fn take(&mut self, target: &Location, session: Uuid, (step, revision): (Uuid, u32)) -> bool {
        let valid = self.0.get(&session).is_some_and(|prepared| {
            prepared.expires > Instant::now()
                && prepared.target == *target
                && prepared.step == step
                && prepared.revision == revision
        });
        if valid {
            self.0.remove(&session);
        }
        valid
    }
}

impl Runner {
    pub(super) fn prepare_workflow(
        &mut self,
        target: Location,
        step: Uuid,
    ) -> Result<WorkflowOutcome, String> {
        let workflow = self.read_workflow(&target)?;
        let revision = workflow.control_revision();
        let draft = workflow
            .next_pending()
            .filter(|next| next.id == step)
            .ok_or_else(unavailable)?
            .draft
            .clone();
        if !self.workflow_confirmations.room() {
            return Err("Too many workflow confirmations are open. Try again soon.".into());
        }
        let TerminalOutcome::ProjectScripts { scripts, .. } =
            self.script_for_workflow(&target, ScriptAction::List)?
        else {
            return Err("The project scripts could not be read.".into());
        };
        let script = scripts
            .into_iter()
            .find(|script| script.draft.id == draft.script && script.revision == draft.revision)
            .ok_or("The project script changed. Create a workflow using its current revision.")?;
        let TerminalOutcome::ScriptPrepared { session } = self.script_for_workflow(
            &target,
            ScriptAction::Prepare {
                id: draft.script,
                revision: draft.revision,
            },
        )?
        else {
            return Err("The project script confirmation was not issued.".into());
        };
        self.workflow_confirmations.0.insert(
            session,
            Confirmation {
                target,
                step,
                revision,
                expires: Instant::now() + CONFIRMATION_TIME,
            },
        );
        Ok(WorkflowOutcome::Prepared {
            step,
            session,
            script,
        })
    }

    pub(super) fn run_workflow(
        &mut self,
        target: &Location,
        step: Uuid,
        session: Uuid,
    ) -> Result<WorkflowOutcome, String> {
        let workflow = self.read_workflow(target)?;
        if workflow
            .steps()
            .iter()
            .any(|item| item.id == step && attempt(item.state) == Some(session))
        {
            return Ok(WorkflowOutcome::Saved {
                state: workflow.clone(),
            });
        }
        let draft = workflow
            .next_pending()
            .filter(|next| next.id == step)
            .ok_or_else(unavailable)?
            .draft
            .clone();
        let revision = workflow.control_revision();
        if !self
            .workflow_confirmations
            .take(target, session, (step, revision))
        {
            return Err("Review this workflow step before running it.".into());
        }
        if self.workflow_script_status(target, session).is_some() {
            return Err("This script session was already submitted. Review the step again.".into());
        }
        let reserved = self.update_workflow(target, |workflow| {
            workflow
                .reserve(step, session)
                .map_err(|error| error.to_string())
        })?;
        // The reservation is synced before the terminal is asked to start the script.
        let result = self.script_for_workflow(
            target,
            ScriptAction::Run {
                id: draft.script,
                revision: draft.revision,
                session,
                rows: 24,
                cols: 80,
            },
        );
        if matches!(result, Ok(TerminalOutcome::Ready)) {
            return Ok(reserved);
        }
        self.update_workflow(target, |workflow| {
            workflow
                .uncertain(step, session)
                .map_err(|error| error.to_string())
        })
    }

    pub(super) fn reconcile_workflow(&mut self, target: &Location) -> Result<(), String> {
        let attempts: Vec<_> = self
            .read_workflow(target)?
            .steps()
            .iter()
            .filter_map(|item| match item.state {
                StepState::Reserved { attempt } | StepState::EffectsUnconfirmed { attempt, .. } => {
                    Some((item.id, attempt, item.state))
                }
                StepState::Pending | StepState::Reported { .. } => None,
            })
            .collect();
        let updates: Vec<_> = attempts
            .into_iter()
            .filter_map(|(step, session, state)| {
                let result = match self.workflow_script_status(target, session) {
                    Some(ScriptRunStatus::Exited { code }) => Some(code),
                    Some(ScriptRunStatus::Submitted) => return None,
                    _ if matches!(state, StepState::Reserved { .. }) => None,
                    _ => return None,
                };
                Some((step, session, result))
            })
            .collect();
        if updates.is_empty() {
            return Ok(());
        }
        self.update_workflow(target, |workflow| {
            for (step, session, result) in updates {
                let applied = if let Some(result) = result {
                    workflow.observe(step, session, result)
                } else {
                    workflow.uncertain(step, session)
                };
                applied.map_err(|error| error.to_string())?;
            }
            Ok(())
        })?;
        Ok(())
    }

    fn workflow_script_status(
        &mut self,
        target: &Location,
        session: Uuid,
    ) -> Option<ScriptRunStatus> {
        match self.script_for_workflow(target, ScriptAction::Status { session }) {
            Ok(TerminalOutcome::ScriptStatus {
                session: returned,
                status,
            }) if returned == session => Some(status),
            _ => None,
        }
    }
}

fn attempt(state: StepState) -> Option<Uuid> {
    match state {
        StepState::Pending => None,
        StepState::Reserved { attempt }
        | StepState::Reported { attempt, .. }
        | StepState::EffectsUnconfirmed { attempt, .. } => Some(attempt),
    }
}

fn unavailable() -> String {
    WorkflowError::CannotReserve.to_string()
}
