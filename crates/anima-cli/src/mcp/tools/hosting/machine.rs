use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::{
    hosting::machine,
    hub::Hub,
    mcp::{
        arguments::{json, parse},
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Input {
    /// The exact machine ID or name.
    device: String,
}

pub(super) fn definition() -> Definition {
    Definition::new::<Input>(
        "anima_hosting_machine",
        Access::Read,
        Effect::Reads,
        "Read one machine's applications, model copies, Docker storage and routes. Each inventory has its own availability and returns up to 100 rows with the total observed count.",
    )
    .returns(&[
        ("device", "object", "Exact machine ID, name and monitored status."),
        ("applications", "object", "Observed application selections or unavailable."),
        ("models", "object", "Observed model copy IDs and states or unavailable."),
        ("storage", "object", "Observed volume names and Docker usage or unavailable."),
        ("routes", "object", "Observed route IDs and serving blockers or unavailable."),
    ])
}

pub(super) async fn call(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Input = parse(arguments)?;
    Ok(json(&machine::read(hub, &input.device).await?))
}
