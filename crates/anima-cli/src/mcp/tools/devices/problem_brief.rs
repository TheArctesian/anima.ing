use chrono::Utc;
use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::devices::get::resolve;
use crate::hub::Hub;
use crate::mcp::arguments::{parse, present};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;
use crate::problems::collect::collect;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BriefInput {
    /// The device's id or exact name.
    device: String,
}

pub fn definition() -> Definition {
    Definition::new::<BriefInput>(
        "anima_problem_brief",
        Access::Read,
        Effect::Reads,
        "What the hub knows about the problems of one device, in one call: its open problems \
         with their start and last 24 hours, its metrics over 24 hours, the other devices with a \
         problem, the devices that depend on it, and the changes and events of the last 7 days. \
         Start here to find a cause. `gaps` says what could not be read.",
    )
    .returns(&[
        ("device", "string", "The device's name."),
        ("problems", "array", "The checks that are Down or Degraded."),
        (
            "silence",
            "object",
            "Set when the daemon of the device sends nothing.",
        ),
        (
            "manyDown",
            "boolean",
            "More than half of the devices are Down.",
        ),
        (
            "changes",
            "array",
            "Audit entries about the device, newest first.",
        ),
        ("gaps", "array", "What the brief does not hold."),
    ])
}

pub async fn brief(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: BriefInput = parse(arguments)?;
    let id = resolve(hub, &input.device).await?;
    let now = Utc::now();
    let facts = collect(hub, &id, now).await?;
    Ok(Value::Object(present(&problem_brief::brief(facts, now))))
}
