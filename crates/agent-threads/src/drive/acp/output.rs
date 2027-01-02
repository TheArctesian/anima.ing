//! The lines of an ACP program, read as events.

use super::AcpAgent;
use crate::drive::{DriveEvent, MAX_LINE, PlanStep, ProgramRequestId, StepState};
use crate::{MAX_OUTPUT, MAX_TEXT, held};
use serde_json::Value;

impl AcpAgent {
    #[must_use]
    pub fn read(&self, line: &[u8]) -> Vec<DriveEvent> {
        if line.len() > MAX_LINE {
            return vec![self.stops("wrote a line over the limit")];
        }
        let Ok(value) = serde_json::from_slice::<Value>(line) else {
            return vec![self.stops("wrote invalid JSON")];
        };
        if value["jsonrpc"] != "2.0" {
            return vec![self.stops("wrote an invalid ACP frame")];
        }
        match value["method"].as_str() {
            Some("session/request_permission") => vec![self.request(&value).map_or_else(
                || self.stops("wrote an invalid permission request"),
                DriveEvent::Request,
            )],
            Some(_) if value.get("id").is_some() => {
                vec![self.stops("requested an unsupported client method")]
            }
            Some("session/update") => self.update(&value["params"]["update"]),
            Some(_) => Vec::new(),
            None => ProgramRequestId::from_json(&value["id"]).map_or_else(
                || vec![self.stops("wrote a reply without an ID")],
                |id| {
                    vec![DriveEvent::Reply {
                        id,
                        ok: value.get("error").is_none() && value.get("result").is_some(),
                        result: value.get("result").cloned().unwrap_or(Value::Null),
                    }]
                },
            ),
        }
    }

    fn update(&self, update: &Value) -> Vec<DriveEvent> {
        let kind = update["sessionUpdate"].as_str().unwrap_or_default();
        let text = || {
            held(
                update["content"]["text"].as_str().unwrap_or_default(),
                MAX_TEXT,
            )
        };
        match kind {
            "agent_message_chunk" => vec![DriveEvent::TextDelta { text: text() }],
            "agent_thought_chunk" => vec![DriveEvent::ReasoningDelta { text: text() }],
            "tool_call" => vec![self.tool_call(update)],
            "tool_call_update" if self.late_input && update["status"] == "in_progress" => {
                vec![self.tool_call(update)]
            }
            "tool_call_update" => tool_update(update),
            "plan" => vec![DriveEvent::Plan {
                explanation: None,
                steps: update["entries"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .take(200)
                    .map(|entry| PlanStep {
                        step: held(entry["content"].as_str().unwrap_or_default(), MAX_TEXT),
                        state: match entry["status"].as_str() {
                            Some("completed") => StepState::Completed,
                            Some("in_progress") => StepState::InProgress,
                            _ => StepState::Pending,
                        },
                    })
                    .collect(),
            }],
            _ => Vec::new(),
        }
    }

    fn tool_call(&self, update: &Value) -> DriveEvent {
        DriveEvent::ToolCall {
            id: held(update["toolCallId"].as_str().unwrap_or_default(), 1024),
            name: self.tool(&update["title"]),
            input: held(&update["rawInput"].to_string(), MAX_OUTPUT),
            parent: None,
        }
    }

    /// The name of a tool as the program gave it, else one that says whose tool it is.
    pub(super) fn tool(&self, title: &Value) -> String {
        title
            .as_str()
            .map_or_else(|| format!("{} tool", self.name), |title| held(title, 1024))
    }

    /// A line that could wait for an answer, or that is not ACP, stops the turn (THR-046).
    fn stops(&self, what: &str) -> DriveEvent {
        DriveEvent::Unknown {
            what: format!("{} {what}", self.name),
            stops_turn: true,
        }
    }
}

fn tool_update(update: &Value) -> Vec<DriveEvent> {
    if !matches!(update["status"].as_str(), Some("completed" | "failed")) {
        return Vec::new();
    }
    let output = update
        .get("rawOutput")
        .map_or_else(|| update["content"].to_string(), Value::to_string);
    vec![DriveEvent::ToolOutput {
        id: held(update["toolCallId"].as_str().unwrap_or_default(), 1024),
        output: held(&output, MAX_OUTPUT),
        failed: update["status"] == "failed",
        decided_by: None,
        changed_paths: Vec::new(),
    }]
}
