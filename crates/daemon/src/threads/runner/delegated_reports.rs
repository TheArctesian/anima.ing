//! Keep a report scoped to the direct parent and the provider turn that submitted it.

use std::collections::VecDeque;

use agent_threads::control::Change;
use agent_threads::drive::{DriveEvent, TurnOutcome};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Runner, thread::Step};

mod delivery;
use crate::threads::thread_mcp::ReportWords;
use delivery::Delivery;

const REPORT_LIMIT: usize = 384;
const TURN_ID_BYTES: usize = 256;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub(super) struct DelegatedReports(VecDeque<Report>);

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Report {
    parent: Uuid,
    child: Uuid,
    turn: String,
    words: ReportWords,
    outcome: Option<TurnOutcome>,
    #[serde(default)]
    delivery: Delivery,
}

impl DelegatedReports {
    pub(super) fn after_restart(mut self) -> Self {
        for report in &mut self.0 {
            if matches!(report.delivery, Delivery::Waiting { .. }) {
                report.delivery = Delivery::Unconfirmed;
            }
        }
        self
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub(super) fn last(&self, parent: Uuid, child: Uuid) -> Option<Value> {
        self.0
            .iter()
            .rev()
            .find(|item| item.parent == parent && item.child == child && item.outcome.is_some())
            .map(|item| {
                json!({
                    "turn": item.turn,
                    "turn_outcome": item.outcome,
                    "delivery": item.delivery.label(),
                    "untrusted_child_report": item.words
                })
            })
    }

    fn insert(&mut self, report: Report) -> Result<bool, &'static str> {
        if let Some(original) = self
            .0
            .iter()
            .find(|item| item.child == report.child && item.turn == report.turn)
        {
            return if original.parent == report.parent && original.words == report.words {
                Ok(false)
            } else {
                Err("This turn already has a different report.")
            };
        }
        if self.0.len() >= REPORT_LIMIT {
            return Err("The runner's delegated report limit was reached.");
        }
        self.0.push_back(report);
        Ok(true)
    }
}

impl Runner {
    pub(super) fn report_to_parent(&mut self, actor: Uuid, words: ReportWords) -> Value {
        let Some(parent) = self.delegated_starts.owner_of(actor) else {
            return report_refused("This thread has no delegated parent.");
        };
        let Some(turn) = self
            .threads
            .get(&actor)
            .and_then(|thread| thread.live_codex_turn())
        else {
            return report_refused("The runner has no current Codex turn for this report.");
        };
        if turn.is_empty() || turn.len() > TURN_ID_BYTES {
            return report_refused("The provider turn's ID is invalid.");
        }
        let turn = turn.to_owned();
        let before = self.delegated_reports.clone();
        match self.delegated_reports.insert(Report {
            parent,
            child: actor,
            turn: turn.clone(),
            words,
            outcome: None,
            delivery: Delivery::Queued,
        }) {
            Err(why) => report_refused(why),
            Ok(true) if !self.written() => {
                self.delegated_reports = before;
                report_refused("The runner could not save this report.")
            }
            Ok(_) => json!({"outcome": "waiting_for_turn", "turn": turn}),
        }
    }

    pub(super) fn observe_delegated_turn(&mut self, child: Uuid, steps: &[Step]) {
        let Some((turn, outcome)) = steps.iter().find_map(ended) else {
            return;
        };
        let Some(index) =
            self.delegated_reports.0.iter().position(|item| {
                item.child == child && item.turn == turn && item.outcome.is_none()
            })
        else {
            return;
        };
        self.delegated_reports.0[index].outcome = Some(outcome);
        if !self.written() {
            self.delegated_reports.0[index].outcome = None;
        }
    }
}

fn ended(step: &Step) -> Option<(&str, TurnOutcome)> {
    if let Step::Change(Change::Said {
        event:
            DriveEvent::TurnEnded {
                outcome,
                source_turn: Some(turn),
                ..
            },
    }) = step
    {
        Some((turn, *outcome))
    } else {
        None
    }
}

fn report_refused(reason: &str) -> Value {
    json!({"outcome": "refused", "reason": reason})
}
