use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    domains::ingress::{self, Mode},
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
struct Prepare {
    /// ID of a confirmed Hosting domain connection.
    connection: String,
    /// The exact mode to propose. Manual DNS is available.
    mode: Mode,
    /// The selected revision when replacing ingress guidance.
    expected_revision: Option<i64>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Inspect {
    /// ID of a confirmed Hosting domain connection.
    connection: String,
    /// Optional proposal ID from the preparation tool.
    request: Option<String>,
}

pub(super) fn prepare_definition() -> Definition {
    Definition::new::<Prepare>(
        "anima_domain_ingress",
        Access::Permitted(KeyPermission::HostingDomainRequest),
        Effect::Adds,
        "Prepare exact ingress guidance for a confirmed domain. Use the returned review path to ask \
         the operator to confirm it in the Hub browser. Preparation only records a proposal and \
         makes no network calls. Next: anima_domain_inspect.",
    )
    .returns(&[("proposal", "object", "The exact zone, mode, record guidance when available, revision, digest, expiry and browser review path. A PREVIOUS guidance state requires fresh review before use.")])
}

pub(super) fn inspect_definition() -> Definition {
    Definition::new::<Inspect>(
        "anima_domain_inspect",
        Access::PermittedRead(KeyPermission::HostingDomainRequest),
        Effect::Reads,
        "Inspect the selected guidance, mode availability, a scoped proposal and the separate DNS, \
         origin reachability, certificate and serving states. The read makes no network calls.",
    )
    .returns_nullable("ingress", "object", "The scoped ingress state, or null when absent. A PREVIOUS guidance state requires fresh browser review before using the record.")
}

pub(super) async fn prepare(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Prepare = parse(arguments)?;
    let proposal =
        ingress::prepare(hub, input.connection, input.mode, input.expected_revision).await?;
    Ok(json!({ "proposal": proposal }))
}

pub(super) async fn inspect(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Inspect = parse(arguments)?;
    Ok(json!({ "ingress": ingress::inspect(hub, input.connection, input.request).await? }))
}
