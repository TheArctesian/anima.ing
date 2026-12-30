use agent_threads::{
    drive::Answer as ProviderAnswer,
    offer::{self, Answer},
};
use uuid::Uuid;

use super::super::codex::ThreadMcp;
use super::{ClaudeInput, Driver, ProgramState, RunState, Step, Thread};
use crate::remote_code::{
    command::{Action, Offer, Target},
    launch::ProcessIdentity,
};

impl Thread {
    /// Initialize the provider without submitting a user turn.
    pub(in crate::threads::runner) fn begin_remote(&mut self) -> Vec<Step> {
        self.held = true;
        match &mut self.driver {
            Driver::Claude(_) => {
                self.program = Some(ProgramState::Idle);
                self.row.state = RunState::Idle;
                vec![Step::Write(ClaudeInput::initialize("anima-initialize"))]
            }
            Driver::Codex(codex) => vec![Step::Write(codex.begin())],
            Driver::Grok(_) => Vec::new(),
        }
    }

    /// Gives a Codex thread that did not start yet the server of the tools of a lead; false for
    /// any other thread.
    pub(in crate::threads::runner) fn take_lead_server(
        &mut self,
        config: serde_json::Value,
    ) -> bool {
        let Driver::Codex(codex) = &mut self.driver else {
            return false;
        };
        codex.thread_mcp = Some(ThreadMcp {
            config,
            required: true,
        });
        true
    }

    pub(in crate::threads::runner) fn remote_ready(&self) -> bool {
        self.can_take_a_prompt().is_ok()
            && match &self.driver {
                Driver::Codex(codex) => codex.thread.is_some(),
                Driver::Claude(_) => true,
                Driver::Grok(_) => false,
            }
    }

    pub(in crate::threads::runner) fn remote_offer(&self, process: &ProcessIdentity) -> Offer {
        let process = process.id().to_string();
        let running = self.can_take_a_prompt().is_ok();
        let mut offer = Offer {
            process: process.clone(),
            revision: 0,
            actions: Vec::new(),
            stop_targets: Vec::new(),
            requests: Vec::new(),
        };
        if !running {
            return offer;
        }
        offer.actions.push(Action::Stop);
        offer.stop_targets.push(Target::End {
            process: process.clone(),
        });
        if self.remote_ready()
            && self.turns_waiting() == 0
            && self.open.is_empty()
            && self.row.state == agent_threads::control::RunState::Idle
        {
            offer.actions.push(Action::Prompt);
        }
        if let Driver::Codex(codex) = &self.driver
            && let Some(turn) = codex.turn.as_ref()
        {
            offer.stop_targets.push(Target::Interrupt {
                process,
                turn: turn.clone(),
            });
        }
        // The IDs are UUIDs of version 7, so the oldest request comes first.
        offer.requests = offer::requests(
            self.open
                .iter()
                .filter(|(_, open)| !open.answering)
                .map(|(id, open)| (id.to_string(), &open.request)),
        );
        if !offer.requests.is_empty() {
            offer.actions.push(Action::Answer);
        }
        offer
    }

    pub(in crate::threads::runner) fn remote_answer(
        &self,
        id: Uuid,
        answer: &Answer,
    ) -> Option<ProviderAnswer> {
        let open = self.open.get(&id).filter(|open| !open.answering)?;
        answer.for_program(&open.request)
    }
}
