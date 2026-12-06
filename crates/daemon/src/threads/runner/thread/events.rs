//! What the program of a thread says: each line of its standard output read as events, and
//! what each event changes in the thread. Pure.

use agent_threads::control::{Change, RunState};
use agent_threads::drive::{DriveEvent, ProgramRequestId, ProgramState};
use uuid::Uuid;

use super::{Driver, Step, Thread, closed, said};

impl Thread {
    /// The state now: an open request first (sticky, THR-086), then what the program said.
    fn state(&self) -> RunState {
        if self.row.state == RunState::Stopped {
            return RunState::Stopped;
        }
        if !self.open.is_empty() {
            return RunState::NeedsYou;
        }
        match self.program {
            None => RunState::Starting,
            Some(ProgramState::Working | ProgramState::NeedsAnswer) => RunState::Working,
            Some(ProgramState::Idle) => RunState::Idle,
        }
    }

    /// A change of the state, when the state or the open requests changed.
    pub(super) fn state_change(&mut self) -> Option<Step> {
        let state = self.state();
        let open: Vec<Uuid> = self.open.keys().copied().collect();
        if state == self.row.state && open == self.row.open {
            return None;
        }
        self.row.state = state;
        self.row.open = open;
        Some(Step::Change(Change::State {
            state,
            row: Box::new(self.row.clone()),
        }))
    }

    /// One line of standard output of the program.
    pub fn line(&mut self, text: &str, new_id: &mut impl FnMut() -> Uuid) -> Vec<Step> {
        let receipt = self.confirm_queued_input(text);
        let events = self.decode(text.as_bytes());
        let ended = events
            .iter()
            .any(|event| matches!(event, DriveEvent::TurnEnded { .. }));
        let used = self.row.usage.clone();
        let mut steps: Vec<_> = receipt.into_iter().collect();
        for event in events {
            let checkpoint = matches!(event, DriveEvent::TurnEnded { .. });
            steps.extend(self.event(event, text, new_id));
            if checkpoint {
                steps.push(Step::Checkpoint);
            }
        }
        if let Driver::Grok(grok) = &mut self.driver {
            steps.extend(
                std::mem::take(&mut grok.writes)
                    .into_iter()
                    .map(Step::Write),
            );
            if grok.failed {
                steps.push(Step::EndProgram);
            }
        }
        // A new use of tokens goes to the clients with the row when no turn runs: the change of
        // the state at the end of a turn carries the use of that turn, and Codex says it many
        // times within a turn (TH112).
        let state = self.state_change();
        let fresh = state.is_none() && self.row.usage != used && self.row.state == RunState::Idle;
        steps.extend(state.or_else(|| fresh.then(|| self.row_change())));
        // A change of Codex lands when the turn ended, before the next queued prompt goes.
        steps.extend(self.codex_landed());
        steps.extend(self.next_queued());
        // Last, so that the row with the new branch is the last row that the clients get.
        if ended {
            steps.push(Step::Workspace);
        }
        steps
    }

    fn event(
        &mut self,
        event: DriveEvent,
        line: &str,
        new_id: &mut impl FnMut() -> Uuid,
    ) -> Vec<Step> {
        if let Some(guarded) = self.guard_side_chat_event(&event) {
            return guarded;
        }
        match event {
            DriveEvent::Request(request) => self.asked(request, line, new_id()),
            DriveEvent::RequestClosed { id } => self.program_closed(&id),
            DriveEvent::Reply { id, ok, result } => self.reply(&id, ok, &result),
            DriveEvent::Account { facts } => vec![Step::Account(facts)],
            DriveEvent::Models { models } => vec![Step::Models(models)],
            DriveEvent::Commands { lists } => {
                self.lists = Some(lists);
                Vec::new()
            }
            // A line that could wait for an answer stops the turn (THR-046: fail closed). The
            // open requests stay: only an answer, a stop by the person or the end of the process
            // closes one (THR-087).
            DriveEvent::Unknown {
                stops_turn: true, ..
            } => {
                let mut steps = vec![said(event)];
                steps.extend(self.turn_stop());
                steps.push(Step::Log("turn stopped: a line the runner does not know"));
                steps
            }
            other => {
                // The processes below the program now (its MCP servers) are spared by a stop of
                // a turn: Codex marks when a turn starts; Claude Code says its session (with its
                // servers up) before it works on a prompt.
                let mark = match self.driver {
                    Driver::Codex(_) => matches!(other, DriveEvent::TurnStarted { .. }),
                    Driver::Claude(_) | Driver::Grok(_) => {
                        matches!(other, DriveEvent::Session { .. })
                    }
                };
                self.track(&other);
                let mut steps: Vec<Step> = mark.then_some(Step::Mark).into_iter().collect();
                steps.push(said(other));
                steps
            }
        }
    }

    /// What an event says of the session, the turn and the state of the program.
    fn track(&mut self, event: &DriveEvent) {
        match event {
            DriveEvent::Session { id, model, .. } => {
                if self.row.session.as_deref() != Some(id) {
                    self.codex_turns.clear();
                    self.row.usage = None;
                }
                self.row.session = Some(id.clone());
                if model.is_some() {
                    self.row.model.clone_from(model);
                }
            }
            DriveEvent::TurnStarted { turn } => {
                self.program = Some(ProgramState::Working);
                if let Driver::Codex(codex) = &mut self.driver {
                    codex.turn_started(turn.clone());
                }
            }
            DriveEvent::State { state } => self.program = Some(*state),
            DriveEvent::Usage { usage } => self.track_usage(usage),
            DriveEvent::TurnEnded {
                outcome,
                source_turn,
                ..
            } => {
                if let Some(turn) = source_turn {
                    self.remember_fork_source(turn);
                }
                self.program = Some(ProgramState::Idle);
                self.turn_ended(*outcome);
                if let Driver::Codex(codex) = &mut self.driver {
                    codex.turn_ended();
                }
            }
            _ => {}
        }
    }

    /// The line of a turn that leaves the profile of the folder of Anima did not go, because the
    /// record could not say so first (THR-041): the turn ends as one that Codex refused, so
    /// nothing waits for it and the profile stays.
    pub fn held_back(&mut self, line: &str) -> Vec<Step> {
        if self.grok_prompt(line) {
            self.not_sent(true);
            self.stall();
            let mut steps = vec![said(DriveEvent::Notice {
                text: "Anima could not write its record, so the Grok prompt did not go. Make room on the disk, then send again.".into(),
            })];
            steps.extend(self.state_change());
            return steps;
        }
        let Driver::Codex(codex) = &mut self.driver else {
            return Vec::new();
        };
        let Some(number) = codex.leaving_line(line) else {
            return Vec::new();
        };
        // Codex never saw the line: its call ends as a refused one, with no lines to write.
        let _ = codex.reply(number, false, &serde_json::json!({}));
        let _ = codex.refused_turn();
        self.turn_ended(agent_threads::drive::TurnOutcome::Failed);
        vec![said(DriveEvent::Notice {
            text: "Anima could not write its record, so this turn, which leaves the sandbox of \
                   the folder, did not go. Make room on the disk, then send again."
                .to_owned(),
        })]
    }

    fn reply(&mut self, id: &ProgramRequestId, ok: bool, result: &serde_json::Value) -> Vec<Step> {
        let (Driver::Codex(codex), ProgramRequestId::Number(number)) = (&mut self.driver, id)
        else {
            return self.change_answered(id, ok);
        };
        let opening = codex.waiting_for_side_chat();
        match codex.reply(*number, ok, result) {
            Ok(lines) => {
                let refused = codex.refused_turn();
                let mut steps: Vec<Step> = lines.into_iter().map(Step::Write).collect();
                if self.row.model.is_none() && codex.model_provider.is_some() {
                    self.row.model = codex
                        .side_chat_model()
                        .map(|model| model.as_str().to_owned());
                }
                if opening && !codex.waiting_for_side_chat() {
                    self.row.session.clone_from(&codex.thread);
                    self.program = Some(ProgramState::Idle);
                    steps.push(Step::SideChatReady);
                }
                // A refused `turn/start` is a turn that failed: the queue stops, and the person is told.
                if let Some(why) = refused {
                    self.turn_ended(agent_threads::drive::TurnOutcome::Failed);
                    steps.push(said(DriveEvent::Notice {
                        text: format!("Codex did not start the turn: {why}"),
                    }));
                }
                steps
            }
            // Codex did not start its thread: the program ends, and its end stops the thread.
            Err(fault) => {
                self.last_error = Some(fault.clone());
                vec![said(DriveEvent::Notice { text: fault }), Step::EndProgram]
            }
        }
    }

    fn program_closed(&mut self, id: &ProgramRequestId) -> Vec<Step> {
        let found: Vec<Uuid> = self
            .open
            .iter()
            .filter(|(_, open)| &open.request.id == id)
            .map(|(key, _)| *key)
            .collect();
        found
            .into_iter()
            .map(|key| {
                self.open.remove(&key);
                closed(key, "closed by the program")
            })
            .collect()
    }
}
