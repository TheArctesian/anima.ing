//! An opted-in key reads one explicitly granted application and machine pair (H82).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::{
    applications::history::scoped,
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
struct Scope {
    /// Exact managed application UUID.
    #[schemars(with = "String")]
    application_id: Uuid,
    /// Exact machine UUID in this key's grant.
    #[schemars(with = "String")]
    device_id: Uuid,
    /// One to fifty entries. The default is twenty.
    first: Option<u16>,
    /// Opaque continuation from the same key, application and machine.
    after: Option<String>,
}

pub(in crate::mcp::tools::devices) fn definition() -> Definition {
    Definition::new::<Scope>(
        "anima_application_history",
        Access::KeyRead(KeyPermission::ApplicationHistory),
        Effect::Reads,
        "Read one application and machine pair granted to this key for its current managed installation. Includes stamped rollbacks on supported Hubs. Each entry has a state, fixed reason, timestamps and an opaque summary ID. No actor names, logs or job selectors.",
    ).returns(&[
        ("applicationId", "string", "The requested managed application."),
        ("deviceId", "string", "The requested machine."),
    ])
    .returns_nullable("history", "object", "The scoped page, or null when unavailable to this grant.")
}

pub(in crate::mcp::tools::devices) async fn call(
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    let input: Scope = parse(arguments)?;
    Ok(json(
        &scoped::read(
            hub,
            (input.application_id, input.device_id),
            (input.first.unwrap_or(20), input.after),
        )
        .await?,
    ))
}
