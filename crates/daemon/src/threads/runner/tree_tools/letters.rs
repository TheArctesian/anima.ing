//! The letters between the threads of a tree (THR-068, THR-110, THR-200, THR-201): each is
//! posted in its envelope, goes to the program of its thread at most once, as the next turn of
//! that thread and never as an interrupt, and waits for the person at the rate of its tree.

use agent_threads::control::{Action, Change, Guidance, Outcome, Refusal, RunState};
use agent_threads::drive::{DriveEvent, Mode};
use agent_threads::tree::{
    Delivery, Envelope, Letter, LetterKind, MOST_TREE_LETTERS, Route, Target, route,
};
use serde_json::json;
use uuid::Uuid;

use super::reads::rendered;
use super::{Answer, OUTSIDE, SOURCE};
use crate::threads::runner::calls::send::Sender;
use crate::threads::runner::log::Kind;
use crate::threads::runner::{Runner, socket};

impl Runner {
    /// Posts a letter of `actor` to `to`, a different thread of its tree. At the rate of the
    /// tree the letter is held and the tree waits for the person (THR-110).
    pub(super) fn post_letter(
        &mut self,
        actor: Uuid,
        (to, kind): (Uuid, LetterKind),
        text: &str,
    ) -> Answer {
        let forest = self.forest();
        if to == actor || !forest.same_tree(actor, to) {
            return Err(OUTSIDE.to_owned());
        }
        if kind == LetterKind::Report {
            return Err("A report goes to your parent by itself at the end of each of your turns: end your last message with the form of your brief.".to_owned());
        }
        let root = forest.root(actor);
        if self.tree.mail.waiting_for(&forest.members(root)) >= MOST_TREE_LETTERS {
            return Err(format!(
                "{MOST_TREE_LETTERS} letters already wait for the threads of your tree: wait until they are read, or until the person lets the tree go on."
            ));
        }
        // The turn that runs now: one more than the turns that ended, whose count the record
        // keeps across a restart (TH84).
        let turn = self
            .tree
            .saved
            .turns
            .get(&actor)
            .copied()
            .unwrap_or_default()
            + 1;
        let now = chrono::Utc::now();
        let mut letter = Letter {
            id: Uuid::now_v7(),
            envelope: Envelope::seal((actor, to), turn, kind, text),
            state: Delivery::Queued,
            posted: now,
            why: None,
        };
        if let Some(held) = self.tree_hold(root) {
            letter.state = Delivery::Held;
            letter.why = Some(held);
        } else if let Err(over) = self.tree.rates.letter(root, (actor, to), now) {
            self.hold_tree(root, &over.to_string(), None);
            letter.state = Delivery::Held;
            letter.why = Some(over.to_string());
        }
        let (id, state, cut) = (letter.id, letter.state, letter.envelope.cut());
        self.tree
            .mail
            .post(letter)
            .map_err(|full| full.to_string())?;
        self.note_from(
            SOURCE,
            (Kind::Prompt, Some(actor)),
            "an agent posted a letter in its tree",
        );
        self.save();
        Ok(json!({ "letter": id, "state": state, "cut": cut }))
    }

    /// Why the tree of `root` waits for the person, when it does.
    pub(super) fn tree_hold(&self, root: Uuid) -> Option<String> {
        self.threads.get(&root)?.row.tree_held.clone()
    }

    /// The tree of `root` waits for the person: its root says why, and its root goes to "Needs
    /// you" in the list (THR-066, THR-110). At a soft limit, `limit` names it (THR-114).
    pub(super) fn hold_tree(&mut self, root: Uuid, why: &str, limit: Option<Guidance>) {
        let Some(thread) = self.threads.get_mut(&root) else {
            return;
        };
        let named = limit.is_some() && thread.row.tree_limit.is_none();
        if thread.row.tree_held.is_some() && !named {
            return;
        }
        if thread.row.tree_held.is_none() {
            thread.row.tree_held = Some(why.to_owned());
        }
        thread.row.tree_limit = thread.row.tree_limit.or(limit);
        let change = Change::State {
            state: thread.row.state,
            row: Box::new(thread.row.clone()),
        };
        self.publish(root, change);
        let answer = if limit.is_some() {
            "Answer with `anima agents tree raise <thread>` or `anima agents tree keep <thread>`."
        } else {
            "Let it go on with `anima agents tree release <thread>`."
        };
        let event = DriveEvent::Notice {
            text: format!("The agents of this tree wait for you: {why} {answer}"),
        };
        self.publish(root, Change::Said { event });
        self.note_from(
            SOURCE,
            (Kind::Refusal, Some(root)),
            "a tree met its rate and waits for the person",
        );
        self.save();
    }

    /// Gives each letter that waits for a thread whose turn ended to that thread, one for each
    /// thread, as its next turn. A letter is taken before its write, so it never goes twice.
    pub(in crate::threads::runner) async fn deliver_letters(&mut self) {
        let forest = self.forest();
        let waiting: Vec<(Uuid, Uuid)> = self
            .threads
            .keys()
            .filter_map(|to| Some((self.tree.mail.next_for(*to)?.id, *to)))
            .collect();
        for (letter, to) in waiting {
            let root = forest.root(to);
            let Some(thread) = self.threads.get(&to) else {
                continue;
            };
            if self.tree_hold(root).is_some() {
                continue;
            }
            let target = Target {
                state: thread.row.state,
                bypass: thread.row.mode == Mode::FullAccess,
                // No steer of an agent yet: the receipt of a steer by its stable ID is not measured
                // for either program, so each letter goes as the next turn (THR-201).
                steers: false,
            };
            match route(target) {
                Route::Hold => {
                    if self.tree.mail.hold_for(
                        to,
                        "the thread is stopped; it gets the letter when it runs again",
                    ) {
                        self.save();
                    }
                }
                // An interrupted turn can still be pending after stop. Only a send needs to wait.
                Route::NextTurn if thread.turns_waiting() == 0 => {
                    self.deliver_letter(letter, (to, root)).await;
                }
                Route::Wait | Route::Steer | Route::NextTurn => {}
            }
        }
    }

    async fn deliver_letter(&mut self, letter: Uuid, (to, root): (Uuid, Uuid)) {
        if let Err(over) = self.tree.rates.turn(root, chrono::Utc::now()) {
            self.hold_tree(root, &over.to_string(), None);
            return;
        }
        let Some(envelope) = self.tree.mail.take(letter) else {
            return;
        };
        self.save();
        let Some(text) = rendered(&envelope) else {
            self.tree
                .mail
                .not_written(letter, "no fence could be drawn");
            return;
        };
        let (back, _frames) = socket::internal_caller();
        let send = Action::Send {
            thread: to,
            text,
            attachments: Vec::new(),
            skills: Vec::new(),
        };
        if let Err(why) = self.send(send, back, Sender::Agent).await {
            let words = crate::threads::runner::calls::refusal_word(&why);
            self.tree.mail.not_written(letter, words);
        } else {
            self.note_from(
                SOURCE,
                (Kind::Prompt, Some(to)),
                "a letter of its tree went as its next turn",
            );
        }
        self.save();
    }

    /// The person lets the tree of `thread` go on: its hold ends, its counts start again and its
    /// held letters wait again for their threads (THR-110).
    pub(in crate::threads::runner) fn release_call(&mut self, thread: Uuid) -> Outcome {
        let forest = self.forest();
        let root = forest.root(thread);
        let Some(row) = self.threads.get_mut(&root).map(|thread| &mut thread.row) else {
            return Outcome::Refused {
                why: Refusal::UnknownThread,
            };
        };
        row.tree_held = None;
        row.tree_limit = None;
        let change = Change::State {
            state: row.state,
            row: Box::new(row.clone()),
        };
        self.publish(root, change);
        self.tree.rates.release(root);
        let running: Vec<Uuid> = forest
            .members(root)
            .into_iter()
            .filter(|id| {
                self.threads
                    .get(id)
                    .is_some_and(|thread| thread.row.state != RunState::Stopped)
            })
            .collect();
        self.tree.mail.release(&running);
        self.note(Kind::Answer, Some(root), "the person let the tree go on");
        // A start that waits at a soft limit keeps its question: only an answer ends it.
        if let Some(limit) = self.waiting_in(root) {
            let words = super::limits::limit_words(self.limits, limit);
            self.hold_tree(root, &words, Some(limit));
        }
        self.save();
        Outcome::Ok
    }
}
