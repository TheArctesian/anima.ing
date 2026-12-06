//! Proof that the provider accepted queued input. Admission to the holder's input
//! buffer is independent of provider delivery.

use std::collections::{BTreeMap, HashMap};

use agent_threads::drive::{DriveEvent, MAX_LINE, ProgramRequestId};
use agent_threads::git::workspace::RoundState;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

use super::{Driver, Step, Thread, said};

#[derive(Debug, Default)]
pub(super) struct Receipts {
    live: HashMap<Uuid, ProgramRequestId>,
    pid: Option<u32>,
    claude: Option<ClaudeReceipts>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct ClaudeReceipts {
    pid: u32,
    session: String,
    ids: BTreeMap<Uuid, String>,
}

impl Receipts {
    pub(super) fn remove(&mut self, queued: &Uuid) {
        self.live.remove(queued);
        if let Some(claude) = &mut self.claude {
            claude.ids.remove(queued);
        }
    }
}

impl Thread {
    pub(in crate::threads::runner) fn receipt_process(&mut self, pid: Option<u32>) {
        let receipts = &mut self.queue_receipts;
        if receipts.pid.is_some() && receipts.pid != pid {
            receipts.live.clear();
        }
        receipts.pid = pid;
        if receipts
            .claude
            .as_ref()
            .is_some_and(|claude| Some(claude.pid) != pid)
        {
            receipts.claude = None;
        }
    }

    pub(super) fn saved_claude_receipts(&self) -> Option<ClaudeReceipts> {
        self.queue_receipts
            .claude
            .as_ref()
            .filter(|known| !known.ids.is_empty())
            .cloned()
    }

    pub(super) fn restore_claude_receipts(&mut self, saved: Option<ClaudeReceipts>) {
        if !self.claude_queue_replay || !matches!(self.driver, Driver::Claude(_)) {
            return;
        }
        self.queue_receipts.claude = saved
            .filter(|saved| saved.pid != 0 && Some(&saved.session) == self.row.session.as_ref())
            .map(|mut saved| {
                saved.ids.retain(|id, _| {
                    self.row
                        .queued
                        .iter()
                        .any(|queued| queued.id == *id && queued.maybe_sent)
                });
                saved
            });
    }
}

impl Thread {
    /// Bind a queued dispatch to a provider reply. Claude replays the UUID supplied
    /// with the input. Codex and Grok answer the JSON-RPC request ID.
    pub fn expect_queue_receipt(&mut self, queued: Uuid, line: &mut String) -> bool {
        let Ok(mut input) = serde_json::from_str::<Value>(line) else {
            return false;
        };
        let id = match &self.driver {
            Driver::Claude(_) if self.claude_queue_replay && input["type"] == "user" => {
                let receipt = Uuid::now_v7().to_string();
                input["uuid"] = Value::String(receipt.clone());
                *line = input.to_string();
                Some(ProgramRequestId::Text(receipt))
            }
            Driver::Codex(_)
                if matches!(input["method"].as_str(), Some("turn/start" | "turn/steer")) =>
            {
                input["id"].as_i64().map(ProgramRequestId::Number)
            }
            Driver::Grok(_) if input["method"] == "session/prompt" => text_id(&input["id"]),
            _ => None,
        };
        let durable = match (&self.driver, &id) {
            (Driver::Claude(_), Some(ProgramRequestId::Text(receipt))) => {
                self.remember_claude_receipt(queued, receipt.clone())
            }
            _ => false,
        };
        if let Some(id) = id {
            self.queue_receipts.live.insert(queued, id);
        }
        durable
    }

    pub(super) fn confirm_queued_input(&mut self, line: &str) -> Option<Step> {
        if (self.queue_receipts.live.is_empty() && self.queue_receipts.claude.is_none())
            || line.len() > MAX_LINE
        {
            return None;
        }
        let output: Value = serde_json::from_str(line).ok()?;
        let received = match &self.driver {
            Driver::Claude(_) if output["type"] == "user" && output["isReplay"] == true => {
                text_id(&output["uuid"])
            }
            Driver::Codex(_) if rpc_reply(&output) => {
                output["id"].as_i64().map(ProgramRequestId::Number)
            }
            Driver::Grok(_)
                if output["jsonrpc"] == "2.0"
                    && rpc_reply(&output)
                    && (output["result"]["stopReason"].is_string()
                        || output["error"].is_object()) =>
            {
                text_id(&output["id"])
            }
            _ => None,
        };
        let received = received?;
        let receipts = &self.queue_receipts;
        let queued = receipts
            .live
            .iter()
            .find_map(|(queued, id)| (*id == received).then_some(*queued))
            .or_else(|| self.recovered_claude_receipt(&output, &received))?;
        if output.get("error").is_some() {
            let uncertain = matches!(self.driver, Driver::Grok(_));
            return self.recover_dispatch(queued, uncertain);
        }
        if self.finish_queued_dispatch(queued).is_some() {
            self.review.settled(queued, RoundState::Received);
            return None;
        }
        // The same holder can replay an acknowledged provider line after its Exit.
        // An edit or removal invalidates the matching receipt first.
        self.remove_queued(queued).ok()?;
        self.queue_receipts.remove(&queued);
        self.review.settled(queued, RoundState::Received);
        Some(self.row_change())
    }

    fn remember_claude_receipt(&mut self, queued: Uuid, receipt: String) -> bool {
        let (Some(pid), Some(session)) = (self.queue_receipts.pid, self.row.session.as_ref())
        else {
            return false;
        };
        let slot = &mut self.queue_receipts.claude;
        if slot
            .as_ref()
            .is_none_or(|known| known.pid != pid || known.session != *session)
        {
            *slot = Some(ClaudeReceipts {
                pid,
                session: session.clone(),
                ids: BTreeMap::new(),
            });
        }
        if let Some(known) = slot {
            known.ids.insert(queued, receipt);
        }
        true
    }

    fn recovered_claude_receipt(
        &self,
        output: &Value,
        received: &ProgramRequestId,
    ) -> Option<Uuid> {
        let known = self.queue_receipts.claude.as_ref()?;
        let ProgramRequestId::Text(received) = received else {
            return None;
        };
        if self.queue_receipts.pid != Some(known.pid)
            || self.row.session.as_ref() != Some(&known.session)
            || output["session_id"].as_str() != Some(known.session.as_str())
        {
            return None;
        }
        known
            .ids
            .iter()
            .find_map(|(queued, id)| (id == received).then_some(*queued))
    }

    pub(super) fn unconfirmed_legacy_input(&mut self, queued: Option<Uuid>) -> Vec<Step> {
        if self.claude_queue_replay || !matches!(self.driver, Driver::Claude(_)) {
            return Vec::new();
        }
        let Some(step) = queued.and_then(|id| self.recover_dispatch(id, true)) else {
            return Vec::new();
        };
        vec![
            step,
            said(DriveEvent::Notice {
                text: "This Claude Code session cannot confirm queued delivery. Check the transcript before resending, or start a new session for queue receipts.".into(),
            }),
        ]
    }
}

fn text_id(value: &Value) -> Option<ProgramRequestId> {
    value
        .as_str()
        .map(|id| ProgramRequestId::Text(id.to_owned()))
}

fn rpc_reply(output: &Value) -> bool {
    output.get("method").is_none()
        && (output.get("result").is_some() ^ output.get("error").is_some())
}
