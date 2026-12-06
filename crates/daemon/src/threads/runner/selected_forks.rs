//! Private one-use confirmation and durable replay receipts for selected-turn forks.

use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use agent_threads::control::{
    Lineage,
    selected_fork::{Checkpoint, Outcome},
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::codex::ForkSource;

const MOST_PENDING: usize = 32;
const MOST_RECEIPTS: usize = 128;
const REVIEW_TIME: Duration = Duration::from_mins(5);

#[derive(Clone)]
pub(super) struct ForkStart {
    pub child: Uuid,
    pub origin: Lineage,
    pub source: ForkSource,
    pub checkpoint: Checkpoint,
    pub folder: PathBuf,
    pub repository: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
enum State {
    Creating,
    Ready,
    Unconfirmed,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Receipt {
    child: Uuid,
    parent: Uuid,
    checkpoint: Checkpoint,
    state: State,
}

#[derive(Default)]
pub(super) struct SelectedForks {
    pending: BTreeMap<Uuid, (Instant, ForkStart)>,
    receipts: VecDeque<Receipt>,
}

impl SelectedForks {
    pub fn restored(mut receipts: VecDeque<Receipt>) -> Self {
        for receipt in &mut receipts {
            if receipt.state == State::Creating {
                receipt.state = State::Unconfirmed;
            }
        }
        receipts.truncate(MOST_RECEIPTS);
        Self {
            pending: BTreeMap::new(),
            receipts,
        }
    }

    pub fn receipts(&self) -> VecDeque<Receipt> {
        self.receipts.clone()
    }

    pub fn prepare(&mut self, start: ForkStart) -> Option<Outcome> {
        let now = Instant::now();
        self.pending.retain(|_, (expires, _)| *expires > now);
        let parent = start.origin.parent;
        if let Some(receipt) = self.receipts.iter().find(|receipt| {
            receipt.parent == parent
                && receipt.checkpoint == start.checkpoint
                && receipt.state != State::Ready
        }) {
            return Some(receipt.outcome());
        }
        if let Some((_, existing)) = self.pending.values().find(|(_, existing)| {
            existing.origin.parent == parent && existing.checkpoint == start.checkpoint
        }) {
            return Some(Outcome::Prepared {
                ticket: existing.child,
            });
        }
        if self.pending.len() >= MOST_PENDING || !self.receipt_room() {
            return None;
        }
        let ticket = start.child;
        self.pending.insert(ticket, (now + REVIEW_TIME, start));
        Some(Outcome::Prepared { ticket })
    }

    pub fn consume(&mut self, parent: Uuid, ticket: Uuid) -> Option<ForkStart> {
        let valid = self.pending.get(&ticket).is_some_and(|(expires, start)| {
            *expires > Instant::now() && start.origin.parent == parent
        });
        if !valid || !self.receipt_room() {
            return None;
        }
        let (_, start) = self.pending.remove(&ticket)?;
        self.receipts.push_front(Receipt {
            child: ticket,
            parent,
            checkpoint: start.checkpoint.clone(),
            state: State::Creating,
        });
        if self.receipts.len() > MOST_RECEIPTS
            && let Some(old) = self
                .receipts
                .iter()
                .rposition(|receipt| receipt.state == State::Ready)
        {
            self.receipts.remove(old);
        }
        Some(start)
    }

    pub fn status(&self, parent: Uuid, ticket: Uuid) -> Outcome {
        self.receipts
            .iter()
            .find(|receipt| receipt.parent == parent && receipt.child == ticket)
            .map_or(Outcome::Expired, Receipt::outcome)
    }

    pub fn finish(&mut self, child: Uuid) -> bool {
        self.transition(child, State::Creating, State::Ready)
    }

    pub fn fail(&mut self, child: Uuid) -> bool {
        self.transition(child, State::Creating, State::Unconfirmed)
    }

    pub fn lose_receipt(&mut self, child: Uuid) {
        let _ = self.transition(child, State::Ready, State::Unconfirmed);
    }

    fn receipt_room(&self) -> bool {
        self.receipts.len() < MOST_RECEIPTS
            || self
                .receipts
                .iter()
                .any(|receipt| receipt.state == State::Ready)
    }

    fn transition(&mut self, child: Uuid, from: State, to: State) -> bool {
        let Some(receipt) = self
            .receipts
            .iter_mut()
            .find(|receipt| receipt.child == child && receipt.state == from)
        else {
            return false;
        };
        receipt.state = to;
        true
    }
}

impl Receipt {
    fn outcome(&self) -> Outcome {
        match self.state {
            State::Creating => Outcome::Creating { ticket: self.child },
            State::Ready => Outcome::Ready { child: self.child },
            State::Unconfirmed => Outcome::Unconfirmed { child: self.child },
        }
    }
}

// First covered by the macOS packaged app-server replay. Stable releases from this version
// retain the control until a later replay withdraws it (R-557).
pub(super) fn measured(version: Option<&str>) -> bool {
    if !cfg!(target_os = "macos") {
        return false;
    }
    let Some(version) = version.and_then(|version| version.strip_prefix("codex-cli ")) else {
        return false;
    };
    supported_version(version)
}

fn supported_version(version: &str) -> bool {
    if version == "0.173.0-alpha.4.1" {
        return true;
    }
    let mut parts = version.split('.').map(str::parse::<u32>);
    matches!((parts.next(), parts.next(), parts.next(), parts.next()),
        (Some(Ok(major)), Some(Ok(minor)), Some(Ok(patch)), None)
            if (major, minor, patch) >= (0, 173, 0))
}

pub(super) fn unavailable() -> agent_threads::control::Refusal {
    agent_threads::control::Refusal::CannotChange {
        said:
            "Choose a recorded completed turn in a local Codex worktree with measured fork support."
                .into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_threads::drive::Model;

    #[test]
    fn a_submitted_ticket_can_only_report_uncertainty_after_restart() {
        let parent = Uuid::now_v7();
        let child = Uuid::now_v7();
        let other = Uuid::now_v7();
        let start = ForkStart {
            child,
            origin: Lineage {
                parent,
                source_turn: "chosen".into(),
            },
            source: ForkSource {
                session: "parent-provider-session".into(),
                turn: "chosen".into(),
                model: Model::new("fixture-model").unwrap(),
                provider: "fixture-provider".into(),
            },
            checkpoint: Checkpoint {
                source_turn: "chosen".into(),
                turn_end: 3,
                commit: "a".repeat(40),
            },
            folder: "/owned-worktree".into(),
            repository: "fixture".into(),
        };
        let mut original = SelectedForks::default();
        assert_eq!(
            original.prepare(start.clone()),
            Some(Outcome::Prepared { ticket: child })
        );
        assert!(original.consume(other, child).is_none());
        assert!(original.consume(parent, child).is_some());
        assert_eq!(
            original.prepare(start.clone()),
            Some(Outcome::Creating { ticket: child })
        );
        assert!(original.consume(parent, child).is_none());
        let mut restored = SelectedForks::restored(original.receipts());
        assert_eq!(
            restored.status(parent, child),
            Outcome::Unconfirmed { child }
        );
        assert_eq!(restored.status(other, child), Outcome::Expired);
        assert!(restored.consume(parent, child).is_none());
        assert_eq!(
            restored.prepare(ForkStart {
                child: Uuid::now_v7(),
                ..start
            }),
            Some(Outcome::Unconfirmed { child })
        );
        assert!(!restored.finish(child));
    }
}
