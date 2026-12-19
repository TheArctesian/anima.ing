//! A command of the runner that the holder refused and that no call waits for.

use agent_threads::control::Change;
use agent_threads::drive::DriveEvent;
use uuid::Uuid;

use super::super::Runner;
use crate::threads::wire::{self, Action, Refusal as HolderRefusal};

impl Runner {
    /// The holder refused a command that no call waits for: the log says so, and a line that
    /// did not reach the program is said in its thread.
    pub(in crate::threads::runner) fn not_taken(
        &mut self,
        sent: Option<wire::Command>,
        why: HolderRefusal,
    ) {
        let Some(wire::Command {
            action: Action::Write { thread, .. },
            ..
        }) = sent
        else {
            tracing::warn!(?why, "the holder refused a command of the runner");
            return;
        };
        let Ok(id) = Uuid::parse_str(&thread) else {
            return;
        };
        tracing::warn!(%id, ?why, "the holder did not write a line to the program");
        self.publish(
            id,
            Change::Said {
                event: DriveEvent::Notice {
                    text: "A line did not reach the program: the holder did not take it."
                        .to_owned(),
                },
            },
        );
    }
}

use super::{Caller, HolderOutcome, Kind, Outcome, Pending, Refusal, refused, taken};

impl Runner {
    /// Answers a call that waited for the holder; a refusal goes to the log first (THR-044), as
    /// the refusal of a call that did not wait does.
    pub(super) fn answer_late(
        &mut self,
        back: Option<&Caller>,
        thread: Option<Uuid>,
        result: Outcome,
    ) {
        if let Outcome::Refused { why } = &result {
            self.note(
                Kind::Refusal,
                thread,
                super::super::calls::refusal_word(why),
            );
        }
        if let Some(back) = back {
            back.answer(result);
        }
    }

    pub(super) async fn answered(&mut self, pending: &Pending, outcome: &HolderOutcome) -> Outcome {
        let Some(thread) = self.threads.get_mut(&pending.thread) else {
            return refused(Refusal::UnknownThread);
        };
        if let Some(why) = taken(outcome) {
            thread.answer_failed(pending.request);
            return refused(why);
        }
        let steps = thread.answered(pending.request);
        self.note(Kind::Answer, Some(pending.thread), pending.word);
        let _ = self.apply(pending.thread, steps).await;
        self.save();
        Outcome::Ok
    }
}
