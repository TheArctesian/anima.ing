//! The delivery of letters between threads, at most once (THR-201): each letter has one state,
//! and it goes to the program of its thread only from the state queued or held, which it leaves
//! before the write. A retry, a restart or a second look never writes a letter two times.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::envelope::{Envelope, LetterKind};
use crate::control::RunState;

/// The most letters that the runner keeps; the oldest settled letters go first.
pub const MOST_LETTERS: usize = 256;

/// The state of one letter (THR-201).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Delivery {
    /// It waits for the turn of its thread to end.
    Queued,
    /// It waits for the person: its thread is stopped, or its tree is at the rate (THR-110).
    Held,
    /// It went to the program of its thread.
    Delivered,
    /// It did not go and will not go: the words say why.
    Dropped,
    /// The thread that got the question sent a letter back to the thread that asked.
    Answered,
}

impl Delivery {
    const fn settled(self) -> bool {
        matches!(self, Self::Delivered | Self::Dropped | Self::Answered)
    }
}

/// One letter with its state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Letter {
    pub id: Uuid,
    pub envelope: Envelope,
    pub state: Delivery,
    pub posted: DateTime<Utc>,
    /// Why the letter is held or dropped, in words for the person.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// What the thread that a letter is for does now, for the choice of the way of the letter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    pub state: RunState,
    /// The thread runs with no approvals (Full access): no agent steers it (THR-201).
    pub bypass: bool,
    /// The program can take a steer that cancels no tool call that runs.
    pub steers: bool,
}

/// The way of a letter now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// Into the running turn, at its next step.
    Steer,
    /// As the next turn, now.
    NextTurn,
    /// It waits for the turn, the request or the start of its thread to end.
    Wait,
    /// It waits for the person: the thread is stopped.
    Hold,
}

/// The way of a letter for `target`. It never interrupts a turn (THR-201).
#[must_use]
pub const fn route(target: Target) -> Route {
    match target.state {
        RunState::Stopped => Route::Hold,
        RunState::Idle => Route::NextTurn,
        RunState::Working if target.steers && !target.bypass => Route::Steer,
        RunState::Working | RunState::Starting | RunState::NeedsYou | RunState::Unknown => {
            Route::Wait
        }
    }
}

/// The mailbox is full of letters that did not settle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("too many letters wait for their threads")]
pub struct Full;

/// The letters of the runner, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Mailbox {
    letters: Vec<Letter>,
}

impl Mailbox {
    /// Whether no letter is kept.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.letters.is_empty()
    }

    /// Keeps a new letter; the oldest settled letter goes when the mailbox is full.
    ///
    /// # Errors
    /// [`Full`] when [`MOST_LETTERS`] letters wait and none settled.
    pub fn post(&mut self, letter: Letter) -> Result<(), Full> {
        if self.letters.len() >= MOST_LETTERS {
            let settled = self.letters.iter().position(|old| old.state.settled());
            self.letters.remove(settled.ok_or(Full)?);
        }
        if letter.envelope.kind != LetterKind::Question {
            self.answer_questions(letter.envelope.from, letter.envelope.to);
        }
        self.letters.push(letter);
        Ok(())
    }

    /// The oldest letter for `to` that waits, queued or held.
    #[must_use]
    pub fn next_for(&self, to: Uuid) -> Option<&Letter> {
        self.letters
            .iter()
            .find(|letter| letter.envelope.to == to && !letter.state.settled())
    }

    /// Takes the letter `id` for its write: it is delivered from now on, and only the first
    /// take of a letter that waits gives its envelope.
    pub fn take(&mut self, id: Uuid) -> Option<Envelope> {
        let letter = self
            .letters
            .iter_mut()
            .find(|letter| letter.id == id && !letter.state.settled())?;
        letter.state = Delivery::Delivered;
        letter.why = None;
        Some(letter.envelope.clone())
    }

    /// Holds the letter `id` for the person, when it still waits.
    pub fn hold(&mut self, id: Uuid, why: &str) {
        self.settle_waiting(id, Delivery::Held, why);
    }

    /// Drops the letter `id`: it will not go. A letter that was delivered stays delivered.
    pub fn drop_letter(&mut self, id: Uuid, why: &str) {
        self.settle_waiting(id, Delivery::Dropped, why);
    }

    /// The letter `id` was taken for its write and the write failed: it is dropped, never
    /// written again, as the program may have read it.
    pub fn not_written(&mut self, id: Uuid, why: &str) {
        if let Some(letter) = self.letters.iter_mut().find(|letter| letter.id == id) {
            letter.state = Delivery::Dropped;
            letter.why = Some(why.to_owned());
        }
    }

    /// Each held letter of `threads` waits again: the person let the tree go on.
    pub fn release(&mut self, threads: &[Uuid]) {
        for letter in &mut self.letters {
            if letter.state == Delivery::Held && threads.contains(&letter.envelope.to) {
                letter.state = Delivery::Queued;
                letter.why = None;
            }
        }
    }

    /// The newest report that `from` sent.
    #[must_use]
    pub fn last_report(&self, from: Uuid) -> Option<&Letter> {
        self.letters.iter().rev().find(|letter| {
            letter.envelope.from == from && letter.envelope.kind == LetterKind::Report
        })
    }

    /// The letters from or to one of `threads`, oldest first.
    pub fn of<'a>(&'a self, threads: &'a [Uuid]) -> impl Iterator<Item = &'a Letter> + 'a {
        self.letters.iter().filter(|letter| {
            threads.contains(&letter.envelope.from) || threads.contains(&letter.envelope.to)
        })
    }

    fn settle_waiting(&mut self, id: Uuid, state: Delivery, why: &str) {
        if let Some(letter) = self
            .letters
            .iter_mut()
            .find(|letter| letter.id == id && !letter.state.settled())
        {
            letter.state = state;
            letter.why = Some(why.to_owned());
        }
    }

    /// A letter from `from` to `to` answers each delivered question from `to` to `from`.
    fn answer_questions(&mut self, from: Uuid, to: Uuid) {
        for letter in &mut self.letters {
            let asked = letter.envelope.from == to && letter.envelope.to == from;
            if asked
                && letter.envelope.kind == LetterKind::Question
                && letter.state == Delivery::Delivered
            {
                letter.state = Delivery::Answered;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Delivery, Letter, LetterKind, MOST_LETTERS, Mailbox, Route, Target, route};
    use crate::control::RunState;
    use crate::tree::Envelope;
    use uuid::Uuid;

    fn letter(n: u128, from: u128, to: u128, kind: LetterKind) -> Letter {
        Letter {
            id: Uuid::from_u128(n),
            envelope: Envelope::seal((Uuid::from_u128(from), Uuid::from_u128(to)), 1, kind, "hi"),
            state: Delivery::Queued,
            posted: chrono::DateTime::UNIX_EPOCH,
            why: None,
        }
    }

    #[test]
    fn thr_201_a_letter_is_delivered_at_most_once_across_a_retry() {
        let mut mail = Mailbox::default();
        mail.post(letter(1, 10, 20, LetterKind::Message))
            .expect("room");
        let id = Uuid::from_u128(1);
        assert!(mail.take(id).is_some(), "the first take writes it");
        assert!(mail.take(id).is_none(), "a retry writes nothing");
        mail.not_written(id, "the holder did not take the line");
        assert!(
            mail.take(id).is_none(),
            "a failed write is not written again"
        );
        assert_eq!(mail.next_for(Uuid::from_u128(20)), None);
        // A record that was saved and read back keeps the state, so a restart writes nothing.
        let saved = serde_json::to_string(&mail).expect("saved");
        let mut again: Mailbox = serde_json::from_str(&saved).expect("read");
        assert!(again.take(id).is_none());
    }

    #[test]
    fn thr_201_a_letter_never_interrupts_and_no_agent_steers_a_bypass_thread() {
        let at = |state, bypass, steers| {
            route(Target {
                state,
                bypass,
                steers,
            })
        };
        assert_eq!(at(RunState::Idle, true, false), Route::NextTurn);
        assert_eq!(at(RunState::Working, false, true), Route::Steer);
        assert_eq!(at(RunState::Working, true, true), Route::Wait);
        assert_eq!(at(RunState::Working, false, false), Route::Wait);
        assert_eq!(at(RunState::NeedsYou, false, true), Route::Wait);
        assert_eq!(at(RunState::Stopped, false, true), Route::Hold);
    }

    #[test]
    fn thr_201_a_reply_answers_the_question_and_a_held_letter_waits_again() {
        let mut mail = Mailbox::default();
        mail.post(letter(1, 10, 20, LetterKind::Question))
            .expect("room");
        assert!(mail.take(Uuid::from_u128(1)).is_some());
        mail.post(letter(2, 20, 10, LetterKind::Message))
            .expect("room");
        assert_eq!(
            mail.of(&[Uuid::from_u128(10)]).next().map(|l| l.state),
            Some(Delivery::Answered)
        );
        mail.hold(Uuid::from_u128(2), "stopped");
        assert_eq!(
            mail.next_for(Uuid::from_u128(10)).map(|l| l.state),
            Some(Delivery::Held)
        );
        mail.release(&[Uuid::from_u128(10)]);
        assert_eq!(
            mail.next_for(Uuid::from_u128(10)).map(|l| l.state),
            Some(Delivery::Queued)
        );
    }

    #[test]
    fn thr_201_a_full_mailbox_keeps_the_letters_that_wait() {
        let mut mail = Mailbox::default();
        for n in 0..MOST_LETTERS {
            mail.post(letter(n as u128, 10, 20, LetterKind::Message))
                .expect("room");
        }
        assert!(
            mail.post(letter(9999, 10, 20, LetterKind::Message))
                .is_err()
        );
        assert!(mail.take(Uuid::from_u128(0)).is_some());
        mail.post(letter(9999, 10, 20, LetterKind::Message))
            .expect("the delivered one went");
    }

    #[test]
    fn thr_110_the_last_report_is_the_newest_report_of_the_thread() {
        let mut mail = Mailbox::default();
        mail.post(letter(1, 10, 20, LetterKind::Report))
            .expect("room");
        mail.post(letter(2, 10, 20, LetterKind::Message))
            .expect("room");
        mail.post(letter(3, 10, 20, LetterKind::Report))
            .expect("room");
        assert_eq!(
            mail.last_report(Uuid::from_u128(10)).map(|l| l.id),
            Some(Uuid::from_u128(3))
        );
        assert!(mail.last_report(Uuid::from_u128(20)).is_none());
    }
}
