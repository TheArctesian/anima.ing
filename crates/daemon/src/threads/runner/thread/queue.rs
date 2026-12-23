//! The prompts that wait for the turn of a thread to end (TH109, THR-102): they go one by one,
//! each as the next turn when the turn before it ended well with nothing open for an answer.
//! The queue stops, and keeps its prompts, after an interrupt and after a turn that failed,
//! until the person sends. THR-196 preserves the queue across runner restarts. Pure.

use agent_threads::control::{
    Change, LastTurn, MOST_QUEUED, MOST_QUEUED_BYTES, Queued, Refusal, RunState,
};
use agent_threads::drive::{ProgramState, Prompt, TurnOutcome};
use agent_threads::git::workspace::RoundState;
use uuid::Uuid;

use super::{Step, Thread};

impl Thread {
    /// Puts a prompt at the end of the queue; it goes at once when the thread waits for a
    /// prompt and the queue did not stop.
    ///
    /// # Errors
    /// [`Refusal::NotRunning`] when the program ended or did not start yet, and
    /// [`Refusal::QueueFull`] when [`MOST_QUEUED`] prompts wait, and [`Refusal::BadValue`] for
    /// an empty prompt or one over [`MOST_QUEUED_BYTES`].
    pub fn queue(&mut self, id: Uuid, text: String) -> Result<Vec<Step>, Refusal> {
        self.running()?;
        fits(&text)?;
        if self.row.queued.len() + self.prepared_queue.len() >= MOST_QUEUED {
            return Err(Refusal::QueueFull);
        }
        self.row.queued.push(Queued {
            id,
            text,
            maybe_sent: false,
        });
        Ok(vec![self.row_change()])
    }

    /// New words for a prompt that waits.
    ///
    /// # Errors
    /// [`Refusal::RequestGone`] when the prompt went or was taken out, and [`Refusal::BadValue`]
    /// for words that do not fit.
    pub fn requeue(&mut self, id: Uuid, text: String) -> Result<Vec<Step>, Refusal> {
        fits(&text)?;
        if self.review.is_round(id) {
            return Err(Refusal::CannotChange {
                said: "A queued review keeps the comments that were prepared together.".into(),
            });
        }
        let waiting = self.row.queued.iter_mut().find(|queued| queued.id == id);
        waiting.ok_or(Refusal::RequestGone)?.text = text;
        self.queue_receipts.remove(&id);
        Ok(vec![self.row_change()])
    }

    /// Takes a prompt out of the queue, to send it now or never.
    ///
    /// # Errors
    /// [`Refusal::RequestGone`] when the prompt went or was taken out.
    pub fn unqueue(&mut self, id: Uuid) -> Result<(String, Step), Refusal> {
        let queued = self.remove_queued(id)?;
        self.queue_receipts.remove(&id);
        if !queued.maybe_sent {
            self.review.settled(id, RoundState::Cancelled);
        }
        Ok((queued.text, self.row_change()))
    }

    /// Takes a prompt out of the queue to send it now, while the program runs.
    ///
    /// # Errors
    /// [`Refusal::NotRunning`] when the program ended, and [`Refusal::RequestGone`] when the
    /// prompt went or was taken out.
    pub fn take_queued(&mut self, id: Uuid) -> Result<(String, Step), Refusal> {
        self.running()?;
        if !self.queue_target_ready() {
            return Err(Refusal::NotRunning);
        }
        if self.review.is_round(id)
            && self
                .row
                .queued
                .iter()
                .any(|queued| queued.id == id && queued.maybe_sent)
        {
            return Err(Refusal::CannotChange { said: "Check the conversation for this review before sending any of its comments again.".into() });
        }
        let queued = self.remove_queued(id)?;
        self.prepared_queue.push(queued.clone());
        Ok((queued.text, self.row_change()))
    }

    pub(super) fn remove_queued(&mut self, id: Uuid) -> Result<Queued, Refusal> {
        let at = self.row.queued.iter().position(|queued| queued.id == id);
        Ok(self.row.queued.remove(at.ok_or(Refusal::RequestGone)?))
    }

    pub fn finish_queued_dispatch(&mut self, id: Uuid) -> Option<Queued> {
        self.queue_receipts.remove(&id);
        let at = self
            .prepared_queue
            .iter()
            .position(|queued| queued.id == id)?;
        Some(self.prepared_queue.remove(at))
    }

    #[must_use]
    pub fn has_retained_queue(&self) -> bool {
        !self.row.queued.is_empty() || !self.prepared_queue.is_empty()
    }

    pub fn queue_wire_bytes(&self) -> usize {
        self.row
            .queued
            .iter()
            .chain(&self.prepared_queue)
            .map(wire_bytes)
            .sum()
    }

    fn queue_target_ready(&self) -> bool {
        !matches!(&self.driver, super::Driver::Codex(codex) if codex.thread.is_none())
    }

    /// A turn ended: an interrupt or a failure stops the queue.
    pub(super) fn turn_ended(&mut self, outcome: TurnOutcome) {
        let last = match outcome {
            TurnOutcome::Completed => LastTurn::Done,
            TurnOutcome::Failed => LastTurn::Failed,
            TurnOutcome::Interrupted => LastTurn::Interrupted,
        };
        self.pending = self.pending.saturating_sub(1);
        // Only the end of the last turn that went stops the queue: a late end of a turn that the
        // person stopped before a new prompt does not stop it again.
        self.row.queue_paused |= last != LastTurn::Done && self.pending == 0;
        self.row.last_turn = Some(last);
        self.row.turn_ended = Some(chrono::Utc::now());
    }

    /// A prompt goes to the program. One of the person starts the queue again after its turn; one
    /// of an agent does not (TH109). The prompt is after each mark, also a mark that came from a
    /// clock ahead of this one, or the thread would stay on its shelf (TH61). A client reads
    /// milliseconds, so it is one later.
    pub(super) fn prompted(&mut self, person: bool) {
        let after = self
            .marked
            .map(|at| at + chrono::TimeDelta::milliseconds(1));
        self.row.prompted = after.max(Some(chrono::Utc::now()));
        if person {
            self.row.queue_paused = false;
        }
    }

    /// The person stopped the turn: nothing more goes by itself.
    pub const fn stall(&mut self) {
        self.row.queue_paused = true;
    }

    pub(super) fn recover_prepared_queue(&mut self) {
        self.stall();
        for queued in &self.prepared_queue {
            self.review.settled(queued.id, RoundState::Uncertain);
        }
        let uncertain = self.prepared_queue.drain(..).map(|mut queued| {
            queued.maybe_sent = true;
            queued
        });
        self.row.queued.splice(0..0, uncertain);
    }

    /// A prompt of the queue that did not go waits again, first, with its ID, and the queue stops
    /// until the person sends, so that a holder that refuses does not get it again and again.
    pub fn put_back(&mut self, id: Uuid) -> Option<Step> {
        self.recover_dispatch(id, false)
    }

    pub(super) fn recover_dispatch(&mut self, id: Uuid, uncertain: bool) -> Option<Step> {
        let mut queued = self.finish_queued_dispatch(id)?;
        queued.maybe_sent |= uncertain;
        if queued.maybe_sent {
            self.review.settled(id, RoundState::Uncertain);
        }
        self.stall();
        self.row.queued.insert(0, queued);
        Some(self.row_change())
    }

    /// The first prompt of the queue as the next turn, when the program waits for one with
    /// nothing open for an answer, and the queue did not stop.
    pub fn next_queued(&mut self) -> Vec<Step> {
        let waits = self.held
            && self.row.state != RunState::Stopped
            && self.open.is_empty()
            && self.program == Some(ProgramState::Idle);
        if !waits || self.pending > 0 || self.row.queue_paused || !self.queue_target_ready() {
            return Vec::new();
        }
        let Some(at) = self
            .row
            .queued
            .iter()
            .position(|queued| !self.review.is_round(queued.id))
        else {
            return Vec::new();
        };
        if self.row.queued[at].maybe_sent {
            return Vec::new();
        }
        let queued = self.row.queued.remove(at);
        let Ok(lines) = self.send(&Prompt::plain(&queued.text), false) else {
            self.row.queued.insert(at, queued);
            return Vec::new();
        };
        self.prepared_queue.push(queued.clone());
        let mut steps = vec![Step::SaveQueueDispatch(queued.id)];
        steps.extend(lines.into_iter().map(Step::Write));
        steps.push(Step::Queued(queued));
        steps.push(self.state_change().unwrap_or_else(|| self.row_change()));
        steps
    }

    /// The number of the prompts whose turns did not end.
    #[must_use]
    pub const fn turns_waiting(&self) -> u32 {
        self.pending
    }

    /// The holder did not take a prompt: a turn that it counted will not come.
    pub fn not_sent(&mut self, counted: bool) {
        if counted {
            self.pending = self.pending.saturating_sub(1);
            if let super::Driver::Grok(grok) = &mut self.driver {
                grok.saved.turn = None;
                self.program = Some(ProgramState::Idle);
            }
        }
    }

    /// Whether the thread can take a prompt now.
    ///
    /// # Errors
    /// [`Refusal::NotRunning`] when the program ended or the holder did not start it yet.
    pub fn can_take_a_prompt(&self) -> Result<(), Refusal> {
        self.running()
    }

    fn running(&self) -> Result<(), Refusal> {
        if self.row.state == RunState::Stopped || !self.held || self.waiting_for_side_chat() {
            return Err(Refusal::NotRunning);
        }
        Ok(())
    }

    /// The row as it is now, for the clients.
    pub(super) fn row_change(&self) -> Step {
        Step::Change(Change::State {
            state: self.row.state,
            row: Box::new(self.row.clone()),
        })
    }
}

fn wire_bytes(queued: &Queued) -> usize {
    // Bytes of the JSON string plus a conservative allowance for its identity and flags.
    128 + queued
        .text
        .bytes()
        .map(|byte| match byte {
            0..=31 => 6,
            b'"' | b'\\' => 2,
            _ => 1,
        })
        .sum::<usize>()
}

fn fits(text: &str) -> Result<(), Refusal> {
    if text.trim().is_empty() || text.len() > MOST_QUEUED_BYTES {
        return Err(Refusal::BadValue);
    }
    Ok(())
}
