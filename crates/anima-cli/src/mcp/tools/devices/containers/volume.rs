use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    containers::storage::volume::{ResultRow, read},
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
struct Selection {
    /// The exact device ID or name from inventory.
    device: String,
    /// The exact volume name from `anima_container_storage`.
    volume: String,
}

pub(super) fn definition() -> Definition {
    Definition::new::<Selection>(
        "anima_container_volume", Access::Read, Effect::Reads,
        "Read the reported size, driver and consumer evidence for one exact Docker volume. The observed          names and full IDs come from the same device read. A reported unused volume grants no deletion authority.",
    ).returns_nullable("volume", "object", "Exact device and volume, reported size and reference count, observed consumer pairs, use state, and consumer evidence. Null when the device did not report that volume.")
}

pub(super) async fn call(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Selection = parse(arguments)?;
    let volume = read(hub, &input.device, &input.volume).await?;
    Ok(json!(ResultRow { volume }))
}
