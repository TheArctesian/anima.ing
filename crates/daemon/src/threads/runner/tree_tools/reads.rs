//! The reads of a tree (THR-069, THR-110): the children of a thread, and the state and the last
//! report of a thread of the same tree, never its entries (THR-029).

use agent_threads::control::{Outcome, Refusal};
use agent_threads::tree::{Delivery, Fence};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Answer, OUTSIDE};
use crate::threads::runner::Runner;

/// The most tries to draw a fence that the text of a letter does not hold.
const FENCE_TRIES: usize = 4;

impl Runner {
    /// The thread `actor` and its direct children, each with its state.
    pub(super) fn children_of(&self, actor: Uuid) -> Value {
        let forest = self.forest();
        let state = |id: Uuid| self.threads.get(&id).map(|thread| thread.row.state);
        let children: Vec<Value> = forest
            .children(actor)
            .into_iter()
            .map(|child| {
                let waiting = self
                    .tree
                    .mail
                    .of(&[child])
                    .filter(|letter| letter.envelope.to == child)
                    .filter(|letter| matches!(letter.state, Delivery::Queued | Delivery::Held))
                    .count();
                json!({ "id": child, "state": state(child), "letters_waiting": waiting })
            })
            .collect();
        let waiting = self.waiting_of(actor);
        if waiting.is_empty() {
            json!({ "thread": { "id": actor, "state": state(actor) }, "children": children })
        } else {
            json!({ "thread": { "id": actor, "state": state(actor) }, "children": children, "starts_waiting": waiting })
        }
    }

    /// The state and the last report of `thread`, a thread of the tree of `actor`. The report is
    /// in its envelope: text of a different agent, not trusted (THR-110, THR-200).
    pub(super) fn read_thread(&self, actor: Uuid, thread: Uuid) -> Answer {
        let forest = self.forest();
        if !forest.same_tree(actor, thread) {
            return Err(OUTSIDE.to_owned());
        }
        let row = &self.threads.get(&thread).ok_or(OUTSIDE)?.row;
        let report = self.tree.mail.last_report(thread).and_then(|letter| {
            let text = rendered(&letter.envelope)?;
            Some(json!({
                "turn": letter.envelope.turn,
                "posted": letter.posted,
                "cut": letter.envelope.cut(),
                "envelope": text,
            }))
        });
        Ok(json!({
            "thread": {
                "id": thread,
                "parent": forest.parent(thread),
                "state": row.state,
                "program": row.program,
                "model": row.model,
                "children": forest.children(thread).len(),
            },
            "last_report": report,
        }))
    }

    /// The letters of the tree of `thread`, for the person (THR-072).
    pub(in crate::threads::runner) fn letters_of(&self, thread: Uuid) -> Outcome {
        if !self.threads.contains_key(&thread) {
            return Outcome::Refused {
                why: Refusal::UnknownThread,
            };
        }
        let forest = self.forest();
        let root = forest.root(thread);
        let members = forest.members(root);
        Outcome::Letters {
            letters: self.tree.mail.of(&members).cloned().collect(),
            held: self.tree_hold(root),
        }
    }
}

/// A new fence of random bytes; none when the system gives no random bytes.
fn fence() -> Option<Fence> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).ok()?;
    Some(Fence::from_bytes(bytes))
}

/// The envelope of a letter as its program reads it, in a fence that its text does not hold.
pub(super) fn rendered(envelope: &agent_threads::tree::Envelope) -> Option<String> {
    (0..FENCE_TRIES).find_map(|_| envelope.render(&fence()?))
}
