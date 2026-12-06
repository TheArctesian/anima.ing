//! The completed turns of this exact Codex session, newest at the back.

use super::super::codex::ForkSource;
use agent_threads::drive::{Mode, Prompt};

use super::{DriveEvent, Driver, RunState, Step, Thread};

const RETAINED_TURNS: usize = 200;

impl Thread {
    pub(in crate::threads::runner) fn live_codex_turn(&self) -> Option<&str> {
        let Driver::Codex(codex) = &self.driver else {
            return None;
        };
        self.held.then_some(codex.turn.as_deref()).flatten()
    }

    pub(in crate::threads::runner) fn takes_child_report(&self) -> bool {
        self.row.state == RunState::Idle
            && self.row.provider_address.is_none()
            && self.row.workspace.as_ref().is_some_and(|workspace| {
                workspace.kind == agent_threads::control::WorkspaceKind::Worktree
            })
            && matches!(self.row.mode, Mode::Ask | Mode::AcceptEdits)
            && self.turns_waiting() == 0
            && self.row.queued.is_empty()
            && self.can_take_a_prompt().is_ok()
            && matches!(&self.driver, Driver::Codex(codex) if codex.thread.is_some() && !codex.steers())
    }

    pub(in crate::threads::runner) fn begin_child_report(
        &mut self,
        prompt: &Prompt,
    ) -> Option<(i64, String)> {
        if !self.takes_child_report() {
            return None;
        }
        let Driver::Codex(codex) = &mut self.driver else {
            return None;
        };
        let request = codex.report_prompt(prompt)?;
        self.pending += 1;
        Some(request)
    }

    pub(in crate::threads::runner) fn forget_child_report(&mut self, request: i64) {
        if let Driver::Codex(codex) = &mut self.driver
            && codex.forget_waiting_report(request)
        {
            self.not_sent(true);
        }
    }

    pub(in crate::threads::runner) fn fork_source(&self, turn: &str) -> Option<ForkSource> {
        let Driver::Codex(codex) = &self.driver else {
            return None;
        };
        if !self.row.side_chat_capable
            || self.row.provider_address.is_some()
            || !self.codex_turns.iter().any(|known| known == turn)
        {
            return None;
        }
        let session = self.row.session.as_ref()?;
        if codex.thread.as_ref() != Some(session) {
            return None;
        }
        Some(ForkSource {
            session: session.clone(),
            model: codex.side_chat_model()?,
            provider: codex.model_provider.clone()?,
            turn: turn.to_owned(),
        })
    }

    pub(in crate::threads::runner) fn begin_side_chat(&mut self) -> Vec<Step> {
        let Driver::Codex(codex) = &mut self.driver else {
            return vec![Step::EndProgram];
        };
        self.held = true;
        vec![Step::Write(codex.begin())]
    }

    pub(in crate::threads::runner) fn reject_side_chat(&mut self) {
        if let Driver::Codex(codex) = &mut self.driver {
            codex.reject_side_chat();
        }
        self.row.session = None;
    }

    pub(super) fn waiting_for_side_chat(&self) -> bool {
        matches!(&self.driver, Driver::Codex(codex) if codex.waiting_for_side_chat())
    }

    /// Suppress provider activity until the fork is verified; escalation aborts the child.
    pub(super) fn guard_side_chat_event(&mut self, event: &DriveEvent) -> Option<Vec<Step>> {
        let waiting = self.waiting_for_side_chat();
        let requested = matches!(event, DriveEvent::Request(_));
        let unexpected = matches!(
            event,
            DriveEvent::TurnStarted { .. }
                | DriveEvent::Unknown {
                    stops_turn: true,
                    ..
                }
        );
        if (self.row.lineage.is_some() || self.row.writable_fork.is_some())
            && (requested || (waiting && unexpected))
        {
            self.reject_side_chat();
            return Some(vec![Step::EndProgram]);
        }
        (waiting && !matches!(event, DriveEvent::Reply { .. })).then(Vec::new)
    }

    pub(super) fn remember_fork_source(&mut self, id: &str) {
        if !self.row.side_chat_capable
            || !matches!(self.driver, Driver::Codex(_))
            || self.codex_turns.iter().any(|turn| turn == id)
        {
            return;
        }
        self.codex_turns.push_back(id.to_owned());
        if self.codex_turns.len() > RETAINED_TURNS {
            self.codex_turns.pop_front();
        }
    }
}
