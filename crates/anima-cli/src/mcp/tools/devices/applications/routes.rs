//! Route reads and scoped operator handoffs.

mod check;

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::hub::Hub;
use crate::mcp::arguments::{json, object, parse};
use crate::mcp::catalogue::{Access, KeyPermission};
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;
use crate::routes::{
    diagnosis,
    documents::{RouteList, RouteShow, route_list, route_show},
    remove::request as removal,
    request,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RouteTool {
    List,
    Get,
    Add,
    RequestStatus,
    Check,
    CheckStatus,
    Remove,
    RemoveStatus,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListInput {
    /// Only the names of this application (its id); all names when absent.
    application: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct GetInput {
    /// The route's id (from `anima_route_list`).
    id: String,
    /// Explain the last observed proof and current blocker without checking DNS.
    #[serde(default)]
    diagnose: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PrepareInput {
    /// Exact DNS name for the private web route.
    name: String,
    /// Managed application ID.
    application_id: String,
    /// Machine ID.
    device_id: String,
    /// Observed published host TCP port.
    published_port: u16,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RequestStatusInput {
    /// The exact request ID from `anima_route_add`.
    id: String,
}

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

const REQUEST: &str = "Exact scoped request with target, revision, expiry, state, review path, and any registered route ID and current blocker.";

const ROUTE: &str = "id, name, kind (WEB, REDIRECT, TCP_STREAM, UDP_STREAM), access (PUBLIC: \
                     the internet; PRIVATE: only the nodes of the network of Anima), \
                     applicationId, deviceId, port (null for a redirect), listenPort (the port \
                     of the hub of a stream), protocol, redirectTo, proof (WAITING, PROVEN or LOST), \
                     failedReads, proofRecordName and proofRecordValue (the TXT record that \
                     proves the name), machineConsent, certificateNotAfter, waitsFor (PROOF, \
                     MACHINE_CONSENT, APPLICATION_RECORD, CERTIFICATE; null when it serves), \
                     checkedAt, requests, bytesIn, bytesOut, refused, createdAt.";

impl RouteTool {
    pub const ALL: [Self; 8] = [
        Self::List,
        Self::Get,
        Self::Add,
        Self::RequestStatus,
        Self::Check,
        Self::CheckStatus,
        Self::Remove,
        Self::RemoveStatus,
    ];

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Check => check::prepare_definition(),
            Self::CheckStatus => check::status_definition(),
            Self::List => Definition::new::<ListInput>(
                "anima_route_list",
                Access::Read,
                Effect::Reads,
                "List observed routes for one application or for the hub: \
                 web names, redirects and streams of TCP or UDP, public or private, with the \
                 state of the proof of each name, what it waits for and its counts. A pending \
                 route is not serving. A route is \
                 added with `anima route add` or in the client, and removed with `anima route \
                 remove`; no API key changes one. Next: anima_route_get.",
            )
            .returns(&[
                ("routes", "array", ROUTE),
                ("count", "integer", "How many routes are listed."),
            ]),
            Self::Get => Definition::new::<GetInput>(
                "anima_route_get",
                Access::Read,
                Effect::Reads,
                "One exact route with its access, target, DNS proof, serving blocker and \
                 counters. A certificate expiry is present only when the hub observed it. \
                 With diagnose, distinguish an unchecked name, a completed check without proof \
                 and lost proof. This tool reads saved observations. A person can run Check now in Hosting.",
            )
            .returns(&[
                ("route", "object", ROUTE),
                ("diagnosis", "object", "When requested, dns is NOT_CHECKED, NOT_VERIFIED, PROVEN, LOST or UNKNOWN. nextBlocker is the Hub's first reported blocker, NONE_REPORTED or UNKNOWN. transportNote explains the fixed HTTPS redirect or the stream forwarding path when applicable."),
            ]),
            Self::Add => Definition::new::<PrepareInput>(
                "anima_route_add",
                Access::Permitted(KeyPermission::HostingRouteRequest),
                Effect::Adds,
                "Prepare one exact private HTTPS route for the operator to review in a browser. Pass the review path to the operator.",
            )
            .returns(&[("request", "object", REQUEST)]),
            Self::RequestStatus => Definition::new::<RequestStatusInput>(
                "anima_route_request_status",
                Access::PermittedRead(KeyPermission::HostingRouteRequest),
                Effect::Reads,
                "Read a private route request created by this credential. Use the request ID from anima_route_add.",
            )
            .returns(&[("request", "object", REQUEST)]),
            Self::Remove => Definition::new::<RemoveInput>(
                "anima_route_remove",
                Access::Permitted(KeyPermission::HostingRouteRemovalRequest),
                Effect::Adds,
                "Prepare one exact route removal for an independent operator browser review. Give the operator the review path and follow the scoped request with anima_route_remove_status.",
            )
            .returns(&[("request", "object", REMOVAL)]),
            Self::RemoveStatus => Definition::new::<RemoveStatusInput>(
                "anima_route_remove_status",
                Access::PermittedRead(KeyPermission::HostingRouteRemovalRequest),
                Effect::Reads,
                "Read one route removal request made by this credential. A removed receipt means the Hub committed deletion of that exact route ID.",
            )
            .returns(&[
                ("request", "object", REMOVAL),
                ("checks", "integer", "Number of completed checks when watch is set."),
                ("terminal", "boolean", "Whether the observed result is terminal when watch is set."),
            ]),
        }
    }

    /// Runs the tool.
    ///
    /// # Errors
    /// [`ToolError`] for wrong arguments, an unknown route or the hub's refusal.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::Check => check::prepare(hub, arguments).await,
            Self::CheckStatus => check::status(hub, arguments).await,
            Self::List => {
                let input: ListInput = parse(arguments)?;
                let variables = route_list::Variables {
                    application_id: input.application,
                };
                let routes = hub.run::<RouteList>(variables).await?.application_routes;
                Ok(Value::Object(object([
                    ("routes", json(&routes)),
                    ("count", json!(routes.len())),
                ])))
            }
            Self::Get => {
                let input: GetInput = parse(arguments)?;
                let route = hub
                    .run::<RouteShow>(route_show::Variables { id: input.id })
                    .await?
                    .application_route
                    .ok_or_else(|| {
                        ToolError::Refused(
                            "No route has that id. Call anima_route_list.".to_owned(),
                        )
                    })?;
                if input.diagnose {
                    return Ok(diagnosis::document(&route));
                }
                Ok(Value::Object(object([("route", json(&route))])))
            }
            Self::Add => {
                let input: PrepareInput = parse(arguments)?;
                let result = request::prepare(
                    hub,
                    (
                        input.name,
                        input.application_id,
                        input.device_id,
                        i64::from(input.published_port),
                    ),
                )
                .await?;
                Ok(Value::Object(object([("request", json(&result))])))
            }
            Self::RequestStatus => {
                let input: RequestStatusInput = parse(arguments)?;
                let result = request::status(hub, input.id).await?.ok_or_else(|| {
                    ToolError::Refused(
                        "No private route request has that ID for this credential.".to_owned(),
                    )
                })?;
                Ok(Value::Object(object([("request", json(&result))])))
            }
            Self::Remove => {
                let input: RemoveInput = parse(arguments)?;
                let result = removal::prepare(
                    hub,
                    removal::Proposal {
                        route_id: input.route_id,
                        expected_name: input.expected_name,
                        application_id: input.application_id,
                        device_id: input.device_id,
                    },
                )
                .await?;
                Ok(Value::Object(object([("request", json(&result))])))
            }
            Self::RemoveStatus => {
                let input: RemoveStatusInput = parse(arguments)?;
                if input.watch {
                    Ok(json(&removal::watch(hub, &input.id).await?))
                } else {
                    Ok(Value::Object(object([(
                        "request",
                        json(&removal::status(hub, &input.id).await?),
                    )])))
                }
            }
        }
    }
}
