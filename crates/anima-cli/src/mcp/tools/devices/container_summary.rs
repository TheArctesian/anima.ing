use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    containers::summary,
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Inspect {
    /// The exact device ID from inventory.
    device_id: String,
    /// The full 64-digit container ID from `anima_container_list` or `anima_application_get`.
    container_id: String,
}

pub(super) fn definition() -> Definition {
    Definition::new::<Inspect>(
        "anima_container_inspect", Access::Read, Effect::Reads,
        "Read ordinary inventory for an exact device and container ID. State, health and ports are \
         current inventory observations. The creation time is independent of runtime duration.",
    ).returns_nullable("summary", "object", "Exact device and container IDs, name, image, observed state and health, ports, creation time, and managed application ID. Null if that device has no matching container.")
}

pub(super) async fn read(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Inspect = parse(arguments)?;
    let observed = summary::read(hub, &input.device_id, &input.container_id).await?;
    Ok(json!({ "summary": observed }))
}
