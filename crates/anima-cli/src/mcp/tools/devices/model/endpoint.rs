//! H102 model catalogue evidence via the ordinary authenticated read schema.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    hub::Hub,
    mcp::{
        arguments::{json, parse},
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
    model_library::endpoint,
};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Input {
    /// Exact enrolled device ID.
    #[schemars(with = "String")]
    device: Uuid,
    /// Canonical model, exact alias, or canonical name:tag.
    model: String,
}

pub(super) fn definition() -> Definition {
    Definition::new::<Input>(
        "anima_model_endpoint",
        Access::Read,
        Effect::Reads,
        "Read the canonical model, aliases and catalogue observations for one exact device and model. \
         A catalogue observation is historical and does not check the local listener. Local address \
         use is available only on a supported host.",
    )
    .returns(&[("endpoint", "object", "Exact machine, model, aliases, and reported catalogue loads.")])
}

pub(super) async fn call(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Input = parse(arguments)?;
    let evidence = endpoint::observe(hub, (input.device, &input.model)).await?;
    Ok(json!({ "endpoint": json(&evidence) }))
}
