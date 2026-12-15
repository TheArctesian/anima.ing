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
        "Read recorded restart policies for one managed installation. Check each service for exit conditions and retry limits. Health status alone does not trigger a restart. The 15-minute default is informational. No automatic rollback or move occurs.",
    ).returns(&[
        ("applicationId", "string", "The requested managed application."),
        ("deviceId", "string", "The requested machine."),
        ("reliability", "object", "action.supervisorRestartsExit means at least one recorded service policy allows restart on exit. False also covers missing evidence. A wired method describes support only."),
    ]).returns_nullable("configuration", "object", "The exact recorded observation or null when the tuple is unavailable.")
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

pub(in crate::mcp::tools::devices) fn diff_definition() -> Definition {
    Definition::new::<configuration::diff::Args>(
        "anima_application_diff",
        Access::PermittedRead(KeyPermission::ApplicationConfiguration),
        Effect::Reads,
        "Compare one local restart declaration with a fresh authorized configuration read. Supply the exact version and service from anima_application_config. No draft is stored and no setting changes.",
    ).returns(&[
        ("applicationId", "string", "Managed application."),
        ("deviceId", "string", "Installed machine."),
        ("version", "string", "Recorded version."),
        ("recordedAt", "string", "Receipt time."),
        ("service", "string", "Selected service."),
        ("after", "object", "Proposed declaration."),
        ("changed", "boolean", "Whether the declarations differ."),
        ("restartImpact", "string", "Unknown."),
        ("engineSupport", "string", "Unknown."),
        ("rollback", "string", "Unknown."),
    ]).returns_nullable("before", "object", "Recorded declaration or null.")
}

pub(in crate::mcp::tools::devices) async fn diff(
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    let input: configuration::diff::Args = parse(arguments).map_err(|_| {
        ToolError::Refused("Supply one valid restart declaration and exact target.".into())
    })?;
    Ok(json(&input.compare(hub).await?))
}
