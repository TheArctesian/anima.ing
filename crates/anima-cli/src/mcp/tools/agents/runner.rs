//! The tool `anima_code_runner`: the state of the runner of the hub (K12 Section 12, TH215). It
//! takes nothing and returns the fields of `hubRunner`, which hold no sign-in, path or token
//! (MCP-004).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::bots::runner::read;
use crate::hub::Hub;
use crate::mcp::arguments::parse;
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NoInput {}

#[must_use]
pub fn definition() -> Definition {
    Definition::new::<NoInput>(
        "anima_code_runner",
        Access::Read,
        Effect::Reads,
        "The state of the runner of the hub that runs bots of Code: NOT_INSTALLED, DOWN, \
         VERSION_MISMATCH, EGRESS_OPEN, TOO_SMALL or READY; its version, slots, active runs, \
         programs with their versions, memory and processor limits, the time it was last seen, \
         and what it found of its route out. It holds no sign-in, path or token.",
    )
    .returns(&[(
        "runner",
        "object",
        "state, version, slots, activeRuns, programs {program, version, installed}, memoryMib, \
         processors, seenAt, egress.",
    )])
}

/// Reads `hubRunner`.
///
/// # Errors
/// [`ToolError`] for an argument or the hub's refusal.
pub async fn call(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let NoInput {} = parse(arguments)?;
    let runner = read(hub).await?;
    let runner = serde_json::to_value(&runner).unwrap_or_default();
    Ok(serde_json::json!({ "runner": runner }))
}
