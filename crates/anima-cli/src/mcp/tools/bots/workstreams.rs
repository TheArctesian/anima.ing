//! The two tools of workstreams, in the set `bots` (WKS-030, task WK3). They only read: the hub
//! refuses each change of a workstream to an API key and to a declared agent, so no tool makes,
//! changes, decides or deletes one.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::descriptions::NoInput;
use crate::failure::Failure;
use crate::hub::Hub;
use crate::mcp::arguments::{json, object, parse, short};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;
use crate::workstreams::read::{all, full};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WorkstreamTool {
    List,
    Get,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkstreamInput {
    /// The workstream's ID or exact name (see `anima_workstream_list`).
    workstream: String,
}

/// The fields of a workstream that the list shows, beside its counts.
const SUMMARY: [&str; 6] = ["id", "name", "state", "level", "revision", "projectIds"];

/// The parts of the brief, in the order of K1.
const BRIEF: [&str; 4] = ["purpose", "notPartOfIt", "finishedWhen", "openQuestions"];

impl WorkstreamTool {
    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::List => Definition::new::<NoInput>(
                "anima_workstream_list",
                Access::Read,
                Effect::Reads,
                "Lists the workstreams of Code, the ones that wait for the person first: name, \
                 state, level, projects, the count of pieces and how many pieces and questions \
                 wait for the person. Only the person changes a workstream. Use \
                 anima_workstream_get for one.",
            )
            .returns(&[("workstreams", "array", "The workstreams.")]),
            Self::Get => Definition::new::<WorkstreamInput>(
                "anima_workstream_get",
                Access::Read,
                Effect::Reads,
                "One workstream: its brief, its projects, the branches of its merges, its pieces \
                 in the order of the work, its decisions and the summary of its lead. The hub sets the state of a piece \
                 from facts (threads and pull requests), never from what an agent says. Only the \
                 person accepts a piece or answers a question: ask the person.",
            )
            .returns(&[
                (
                    "workstream",
                    "object",
                    "The workstream, without the lists below.",
                ),
                ("brief", "array", "The parts of the brief: part and body."),
                ("pieces", "array", "The pieces in the order of the work."),
                (
                    "decisions",
                    "array",
                    "The open questions first, then the decisions.",
                ),
                (
                    "summary",
                    "array",
                    "The last text of the lead, which is an agent: at and body. Empty before the \
                     first one.",
                ),
            ]),
        }
    }

    /// Runs the tool.
    ///
    /// # Errors
    /// [`ToolError`] for wrong arguments, an unknown workstream, or the hub's refusal.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::List => list(hub).await,
            Self::Get => get(hub, arguments).await,
        }
    }
}

async fn list(hub: &Hub) -> Result<Value, ToolError> {
    let streams: Vec<Value> = (all(hub).await?.iter())
        .map(|stream| {
            let waiting = json(&stream.pieces);
            let waiting = waiting.as_array().into_iter().flatten();
            let waiting = waiting.filter(|piece| piece["state"] == "WAITS_FOR_YOU");
            let open = (stream.decisions.iter()).filter(|decision| decision.answer.is_none());
            let mut shown = short(json(stream), &SUMMARY, false);
            shown["pieces"] = json!(stream.pieces.len());
            shown["waitForPerson"] = json!(waiting.count() + open.count());
            shown
        })
        .collect();
    Ok(Value::Object(object([(
        "workstreams",
        Value::Array(streams),
    )])))
}

async fn get(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: WorkstreamInput = parse(arguments)?;
    let stream = full(hub, &input.workstream).await.map_err(lookup)?;
    let mut stream = json(&stream);
    let mut take = |key: &str| {
        let fields = stream.as_object_mut();
        fields
            .and_then(|fields| fields.remove(key))
            .unwrap_or_default()
    };
    let (brief, pieces, decisions) = (take("brief"), take("pieces"), take("decisions"));
    let summary = match (take("summary"), take("summaryAt")) {
        (Value::Null, _) => json!([]),
        (body, at) => json!([{ "at": at, "body": body }]),
    };
    // `body` keeps its line breaks and the larger limit of the text that an agent reads (MCP-008).
    let brief = (BRIEF.iter()).map(|part| json!({ "part": part, "body": brief[part] }));
    let brief = brief.collect();
    Ok(Value::Object(object([
        ("workstream", stream),
        ("brief", brief),
        ("pieces", pieces),
        ("decisions", decisions),
        ("summary", summary),
    ])))
}

/// A missing workstream as a refusal the agent can act on.
fn lookup(failure: Failure) -> ToolError {
    match failure {
        Failure::NotFound { message, .. } => ToolError::Refused(format!(
            "{message} Call anima_workstream_list for the workstreams."
        )),
        other => ToolError::Failed(other),
    }
}
