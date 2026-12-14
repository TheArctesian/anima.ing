use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    domains::wildcard,
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::{Access, KeyPermission},
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Plan {
    /// The confirmed domain connection's ID.
    connection: String,
    /// The current positive revision returned by `anima_domain_inspect`.
    expected_ingress_revision: i64,
}

pub(super) fn definition() -> Definition {
    Definition::new::<Plan>(
        "anima_domain_plan",
        Access::PermittedRead(KeyPermission::HostingDomainRequest),
        Effect::Reads,
        "Preview the desired manual wildcard record for a confirmed domain and reviewed ingress. \
         DNS observations remain unknown. The digest is informational and the preview cannot be applied.",
    )
    .returns_nullable("preview", "object", "The scoped manual preview, its desired record if configured, and separate observation states, or null if absent.")
}

pub(super) async fn read(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Plan = parse(arguments)?;
    let preview = wildcard::plan(hub, input.connection, input.expected_ingress_revision).await?;
    Ok(json!({ "preview": preview }))
}
