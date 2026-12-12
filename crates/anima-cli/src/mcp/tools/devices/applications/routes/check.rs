//! A key may prepare or read its scoped observation. Only the browser operator may execute it.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::{Access, KeyPermission},
        definition::{Definition, Effect},
        outcome::ToolError,
    },
    routes::check_request,
};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ExactId {
    /// The exact route ID for preparation, or the returned request ID for status.
    id: String,
}

const REQUEST: &str = "Exact route and request IDs, revision, expiry, review path and state. A completed observation includes the bounded proof receipt.";

pub(super) fn prepare_definition() -> Definition {
    Definition::new::<ExactId>(
        "anima_route_check",
        Access::Permitted(KeyPermission::HostingRouteRequest),
        Effect::Adds,
        "Prepare one exact route for a separate operator's browser DNS check. Give the operator the returned review path.",
    )
    .returns(&[("request", "object", REQUEST)])
}

pub(super) fn status_definition() -> Definition {
    Definition::new::<ExactId>(
        "anima_route_check_status",
        Access::PermittedRead(KeyPermission::HostingRouteRequest),
        Effect::Reads,
        "Read a route check request made by this credential. A repeated read returns its same retained observation when available.",
    )
    .returns(&[("request", "object", REQUEST)])
}

pub(super) async fn prepare(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let ExactId { id } = parse(arguments)?;
    let request = check_request::prepare(hub, id).await?;
    Ok(json!({ "request": request }))
}

pub(super) async fn status(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let ExactId { id } = parse(arguments)?;
    let request = check_request::status(hub, id).await?;
    Ok(json!({ "request": request }))
}
