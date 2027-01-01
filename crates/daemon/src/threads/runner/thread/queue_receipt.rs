//! Proof that the provider accepted queued input. Admission to the holder's input
//! buffer is independent of provider delivery.

use std::collections::HashMap;

use agent_threads::drive::{DriveEvent, MAX_LINE, ProgramRequestId};
use agent_threads::git::workspace::RoundState;
use serde_json::Value;
use uuid::Uuid;

use super::{Driver, Step, Thread, said};

pub(super) type Receipts = HashMap<Uuid, ProgramRequestId>;

impl Thread {
    /// Bind a queued dispatch to a provider reply. Claude replays the UUID supplied
    /// with the input. Codex and an ACP program answer the JSON-RPC request ID.
    pub fn expect_queue_receipt(&mut self, queued: Uuid, line: &mut String) {
        let Ok(mut input) = serde_json::from_str::<Value>(line) else {
            return;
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
            Driver::Acp(_) if input["method"] == "session/prompt" => text_id(&input["id"]),
            _ => None,
        };
        if let Some(id) = id {
            self.queue_receipts.insert(queued, id);
        }
    }

    pub(super) fn confirm_queued_input(&mut self, line: &str) -> Option<Step> {
        if self.queue_receipts.is_empty() || line.len() > MAX_LINE {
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
            Driver::Acp(_)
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
        let queued = self
            .queue_receipts
            .iter()
            .find_map(|(queued, id)| (*id == received).then_some(*queued))?;
        if output.get("error").is_some() {
            let uncertain = matches!(self.driver, Driver::Acp(_));
            return self.recover_dispatch(queued, uncertain);
        }
        if self.finish_queued_dispatch(queued).is_some() {
            self.review.settled(queued, RoundState::Received);
            return None;
        }
        // The same holder can replay an acknowledged provider line after its Exit.
        // An edit or removal invalidates the matching receipt first.
        self.remove_queued(queued).ok()?;
        self.review.settled(queued, RoundState::Received);
        Some(self.row_change())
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
