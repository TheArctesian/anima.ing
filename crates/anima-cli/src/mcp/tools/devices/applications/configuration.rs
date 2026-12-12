//! Read the scoped recorded configuration under existing operator or granted key authority.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::{
    applications::configuration,
    hub::Hub,
    mcp::{
        arguments::{json, parse},
        catalogue::{Access, KeyPermission},
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Target {
    /// Exact managed application UUID.
    #[schemars(with = "String")]
    application_id: Uuid,
    /// Exact installed device UUID.
    #[schemars(with = "String")]
    device_id: Uuid,
}

pub(in crate::mcp::tools::devices) fn definition() -> Definition {
    Definition::new::<Target>(
        "anima_application_config",
        Access::PermittedRead(KeyPermission::ApplicationConfiguration),
        Effect::Reads,
        "Read the recorded restart declarations, version and receipt time of one current managed installation. Requires operator access or a current grant for this exact application and machine.",
    ).returns(&[
        ("applicationId", "string", "The requested managed application."),
        ("deviceId", "string", "The requested machine."),
        ("configuration", "object", "The exact recorded observation or null when the tuple is unavailable."),
    ])
}

pub(in crate::mcp::tools::devices) async fn call(
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    let input: Target = parse(arguments)?;
    Ok(json(
        &configuration::read(hub, (input.application_id, input.device_id)).await?,
    ))
}
