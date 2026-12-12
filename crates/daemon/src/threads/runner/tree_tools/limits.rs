//! The soft limits of a tree (THR-071, THR-114): a start of an agent that would pass a limit
//! waits for the person, and its tree goes to "Needs you" naming the limit. Only the person
//! answers: a yes raises the limits one step and starts each start that waited and now fits; a
//! no keeps the limits and drops them. No tool of an agent raises a limit.

use agent_threads::control::{Change, Guidance, OVER_LIMIT, Outcome, Refusal};
use agent_threads::drive::DriveEvent;
use agent_threads::tree::TreeCall;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio::sync::oneshot;
use uuid::Uuid;

use super::{Answer, SOURCE};
use crate::threads::runner::Runner;
use crate::threads::runner::log::Kind;

/// The most starts that wait for the person on this computer at one time.
pub(super) const MOST_WAITING: usize = 16;

/// A start of an agent that waits for the answer of the person at a soft limit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WaitingStart {
    pub id: Uuid,
    /// The thread whose agent asked for the start.
    pub parent: Uuid,
    pub limit: Guidance,
    /// The call in its wire form; it is read again, as a call of the agent, before it starts.
    pub call: Value,
    pub asked: DateTime<Utc>,
}

impl Runner {
    /// The start `call` of `actor` would pass `limit`: it waits for the person, and the agent
    /// gets the answer "wait for the person" (THR-114).
    pub(super) fn wait_at_limit(
        &mut self,
        actor: Uuid,
        call: &TreeCall,
        limit: Guidance,
    ) -> Answer {
        if self.tree.saved.waiting.len() >= MOST_WAITING {
            return Err(
                "Too many starts wait for the person already; wait for the person.".to_owned(),
            );
        }
        let id = Uuid::now_v7();
        self.tree.saved.waiting.push(WaitingStart {
            id,
            parent: actor,
            limit,
            call: call.wire(),
            asked: Utc::now(),
        });
        let root = self.forest().root(actor);
        self.hold_tree(root, &limit_words(self.limits, limit), Some(limit));
        self.note_from(
            SOURCE,
            (Kind::Refusal, Some(actor)),
            "a start of an agent waits for the person at a soft limit",
        );
        self.save();
        Ok(json!({
            "state": "waits_for_the_person",
            "start": id,
            "limit": limit,
            "words": format!(
                "Wait for the person. This start would pass the recommended guidance ({}). Only the person can raise the limit; you cannot. If they say yes, the child starts and its reports come to you.",
                limit.words(self.limits)
            ),
        }))
    }

    /// The starts that wait for the person, of the thread `actor`.
    pub(super) fn waiting_of(&self, actor: Uuid) -> Vec<Value> {
        self.tree
            .saved
            .waiting
            .iter()
            .filter(|start| start.parent == actor)
            .map(|start| json!({ "start": start.id, "limit": start.limit }))
            .collect()
    }

    /// The answer of the person at the soft limit of the tree of `thread` (THR-114).
    pub(in crate::threads::runner) async fn answer_limit(
        &mut self,
        thread: Uuid,
        raise: bool,
    ) -> Outcome {
        let forest = self.forest();
        let root = forest.root(thread);
        if !self.threads.contains_key(&root) {
            return Outcome::Refused {
                why: Refusal::UnknownThread,
            };
        }
        let (waiting, others): (Vec<_>, Vec<_>) = std::mem::take(&mut self.tree.saved.waiting)
            .into_iter()
            .partition(|start| forest.root(start.parent) == root);
        self.tree.saved.waiting = others;
        if raise {
            self.limits = self.limits.raised();
        }
        self.release_call(root);
        self.note(
            Kind::Answer,
            Some(root),
            if raise {
                "the person raised the soft limits"
            } else {
                "the person kept the soft limits"
            },
        );
        for start in waiting {
            if raise {
                self.start_waiting(start).await;
            } else {
                self.tell_parent(
                    start.parent,
                    "The person kept the limit: the child that waited was not started.",
                );
            }
        }
        self.save();
        Outcome::Limits {
            limits: self.limits,
        }
    }

    /// Starts a start that waited, checked again as a new call of its agent: at a limit of the
    /// next step it waits again, and the person is asked again (THR-114).
    async fn start_waiting(&mut self, start: WaitingStart) {
        let running = self
            .threads
            .get(&start.parent)
            .is_some_and(|thread| super::tree_capable(&thread.row));
        let Ok(call) = TreeCall::from_wire(&start.call) else {
            return;
        };
        if !running {
            self.tell_parent(
                start.parent,
                "The child that waited for the person was not started: this thread is not running.",
            );
            return;
        }
        let (answer, mut said) = oneshot::channel();
        self.start_child(start.parent, call, answer).await;
        // A wait or a refusal is answered at once; a start is answered later, when its program
        // started, and the loop of the runner must not wait for that here.
        let words = match said.try_recv() {
            Ok(Ok(started)) if started["state"] == "waits_for_the_person" => {
                "The person raised the limit; the child that waited is at the next limit and waits again.".to_owned()
            }
            Ok(Err(why)) => format!("The person raised the limit; the child that waited was not started. {why}"),
            _ => "The person raised the limit; the child that waited starts.".to_owned(),
        };
        self.tell_parent(start.parent, &words);
    }

    /// A notice on the thread `parent` for the person.
    fn tell_parent(&mut self, parent: Uuid, text: &str) {
        let event = DriveEvent::Notice {
            text: text.to_owned(),
        };
        self.publish(parent, Change::Said { event });
    }

    /// The first start that waits in the tree of `root`, with its limit.
    pub(super) fn waiting_in(&self, root: Uuid) -> Option<Guidance> {
        let forest = self.forest();
        self.tree
            .saved
            .waiting
            .iter()
            .find(|start| forest.root(start.parent) == root)
            .map(|start| start.limit)
    }
}

/// Why a tree waits at a soft limit, in words for the person: the limit and the question.
pub(super) fn limit_words(limits: agent_threads::control::Limits, limit: Guidance) -> String {
    format!("an agent asked for {}. {OVER_LIMIT}", limit.words(limits))
}
