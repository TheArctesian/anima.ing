use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    containers::apply::prune::plan::{Class, read},
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Selection {
    /// The device's exact ID or name.
    device: String,
    /// One or more distinct classes: CONTAINERS, NETWORKS or IMAGES.
    classes: Vec<Class>,
}

pub(super) fn definition() -> Definition {
    Definition::new::<Selection>(
        "anima_container_prune_plan",
        Access::Read,
        Effect::Reads,
        "Read Docker's engine-wide estimates for selected cleanup classes. The actual eligible          resources depend on the machine's current policy. Volumes stay outside cleanup.          This tool reads the same usage observation as anima_container_storage.",
    )
    .returns(&[("preview", "object", "Device ID, selected classes, each estimate or null, observation scope and exclusions.")])
}

pub(super) async fn call(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Selection = parse(arguments)?;
    Ok(json!(read(hub, &input.device, &input.classes).await?))
}
