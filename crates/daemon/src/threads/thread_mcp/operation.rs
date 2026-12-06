//! The local broker accepts a bound action with no caller-supplied thread or workspace identity.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{REQUEST_TIME, ReportWords};

const LIST: &str = "anima_thread_children";
const START: &str = "anima_start_child";
const READ: &str = "anima_read_child";
const STOP: &str = "anima_stop_child";
const REPORT: &str = "anima_report_to_parent";
const MAX_BRIEF_BYTES: usize = 16_384;
pub(super) const OPERATION_BYTES: u64 = 100_000;

#[derive(Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub(in crate::threads) enum Operation {
    Children,
    Start { request: Uuid, brief: String },
    Read { child: Uuid },
    Stop { child: Uuid },
    Report { words: ReportWords },
}

impl Operation {
    pub(super) fn tools() -> Value {
        json!({"tools": [
            {
                "name": LIST,
                "description": "Read this runner thread's state and its direct delegated children.",
                "inputSchema": {"type": "object", "properties": {}, "additionalProperties": false},
                "annotations": {"readOnlyHint": true, "openWorldHint": false}
            },
            {
                "name": START,
                "description": "Start an isolated local child with a fresh brief. The runner binds the project, provider, model and access to this thread. Reuse the same request UUID after an uncertain reply.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "request": {"type": "string", "format": "uuid"},
                        "brief": {"type": "string", "minLength": 1, "maxLength": MAX_BRIEF_BYTES}
                    },
                    "required": ["request", "brief"],
                    "additionalProperties": false
                },
                "annotations": {"readOnlyHint": false, "idempotentHint": true, "openWorldHint": false}
            },
            child_tool(READ, "Read the state of a direct delegated child by its runner ID.", true),
            child_tool(STOP, "Stop the running program of a direct delegated child by its runner ID.", false),
            {
                "name": REPORT,
                "description": "Save this delegated child's report for its actual parent after the current provider turn completes. Use concise facts and say what remains unverified.",
                "inputSchema": {
                    "type": "object",
                    "properties": {"found": {"type": "string"}, "remaining": {"type": "string"}, "reference": {"type": "string"}},
                    "required": ["found", "remaining"],
                    "additionalProperties": false
                },
                "annotations": {"readOnlyHint": false, "idempotentHint": true, "openWorldHint": false}
            }
        ]})
    }

    pub(super) fn from_call(params: &Value) -> Option<Self> {
        let arguments = params.get("arguments").and_then(Value::as_object);
        match params["name"].as_str()? {
            LIST if params.get("arguments").is_none()
                || arguments.is_some_and(serde_json::Map::is_empty) =>
            {
                Some(Self::Children)
            }
            START => {
                let arguments = arguments.filter(|value| value.len() == 2)?;
                let request = arguments.get("request")?.as_str()?.parse().ok()?;
                let brief = arguments.get("brief")?.as_str()?.to_owned();
                let start = Self::Start { request, brief };
                start.valid().then_some(start)
            }
            name @ (READ | STOP) => {
                let args = arguments.filter(|value| value.len() == 1)?;
                let child: Uuid = args.get("child")?.as_str()?.parse().ok()?;
                (!child.is_nil()).then_some(if name == READ {
                    Self::Read { child }
                } else {
                    Self::Stop { child }
                })
            }
            REPORT => {
                let words: ReportWords =
                    serde_json::from_value(params.get("arguments")?.clone()).ok()?;
                words.valid().then_some(Self::Report { words })
            }
            _ => None,
        }
    }

    pub(super) fn valid(&self) -> bool {
        match self {
            Self::Children => true,
            Self::Report { words } => words.valid(),
            Self::Read { child } | Self::Stop { child } => !child.is_nil(),
            Self::Start { request, brief } => {
                !request.is_nil() && !brief.trim().is_empty() && brief.len() <= MAX_BRIEF_BYTES
            }
        }
    }

    pub(super) const fn deadline(&self) -> Duration {
        match self {
            Self::Children | Self::Read { .. } | Self::Report { .. } => REQUEST_TIME,
            Self::Start { .. } | Self::Stop { .. } => Duration::from_secs(40),
        }
    }
}

fn child_tool(name: &str, description: &str, read_only: bool) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": { "child": {"type": "string", "format": "uuid"} },
            "required": ["child"],
            "additionalProperties": false
        },
        "annotations": {"readOnlyHint": read_only, "openWorldHint": false}
    })
}
