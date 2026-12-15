use crate::{
    devices::map::{SetDeviceGroup, set_device_group},
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};
use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    device_ids: Vec<String>,
    /// Null or omitted restores automatic grouping. Empty keeps devices separate.
    name: Option<String>,
}

pub fn definition() -> Definition {
    Definition::new::<Input>(
        "anima_device_group", Access::Login, Effect::Sets,
        "Set the shared map group for device IDs. Omit name to restore automatic grouping. An empty name keeps each separate.",
    )
        .returns(&[("updated", "boolean", "Whether the group edit succeeded.")])
}

pub async fn call(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Input = parse(arguments)?;
    let answer = hub
        .run::<SetDeviceGroup>(set_device_group::Variables {
            device_ids: input.device_ids,
            name: input.name,
        })
        .await?;
    Ok(json!({"updated":answer.set_device_group}))
}
