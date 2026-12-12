//! Scoped removal handoff and read-only receipt watch.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::{
    hub::Hub,
    mcp::{
        arguments::{json, object, parse},
        catalogue::{Access, KeyPermission},
        definition::{Definition, Effect},
        outcome::ToolError,
    },
    routes::remove::request,
};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RemoveInput {
    /// Exact route ID from an authorized read or the operator.
    route_id: String,
    /// Expected hostname of the existing route.
    expected_name: String,
    /// Application ID stored on the route.
    application_id: String,
    /// Device ID stored on the route.
    device_id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RemoveStatusInput {
    /// The scoped request ID from `anima_route_remove`.
    id: String,
    /// Read the same receipt until it is removed, expired or the 30-second watch ends.
    #[serde(default)]
    watch: bool,
}

const REMOVAL: &str = "Scoped request ID, revision, expiry, browser review path, state, blocker and optional committed route removal receipt.";

pub(super) fn prepare_definition() -> Definition {
    Definition::new::<RemoveInput>(
        "anima_route_remove",
        Access::Permitted(KeyPermission::HostingRouteRemovalRequest),
        Effect::Adds,
        "Prepare one exact route removal for an independent operator browser review. Give the operator the review path and follow the scoped request with anima_route_remove_status.",
    )
    .returns(&[("request", "object", REMOVAL)])
}

pub(super) fn status_definition() -> Definition {
    Definition::new::<RemoveStatusInput>(
        "anima_route_remove_status",
        Access::PermittedRead(KeyPermission::HostingRouteRemovalRequest),
        Effect::Reads,
        "Read one route removal request made by this credential. A removed receipt means the Hub committed deletion of that exact route ID.",
    )
    .returns(&[
        ("request", "object", REMOVAL),
        ("checks", "integer", "Number of completed checks when watch is set."),
        ("terminal", "boolean", "Whether the observed result is terminal when watch is set."),
    ])
}

pub(super) async fn prepare(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: RemoveInput = parse(arguments)?;
    let result = request::prepare(
        hub,
        request::Proposal {
            route_id: input.route_id,
            expected_name: input.expected_name,
            application_id: input.application_id,
            device_id: input.device_id,
        },
    )
    .await?;
    Ok(Value::Object(object([("request", json(&result))])))
}

pub(super) async fn status(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: RemoveStatusInput = parse(arguments)?;
    if input.watch {
        Ok(json(&request::watch(hub, &input.id).await?))
    } else {
        Ok(Value::Object(object([(
            "request",
            json(&request::status(hub, &input.id).await?),
        )])))
    }
}
