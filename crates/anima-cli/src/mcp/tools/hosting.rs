//! Scoped Hosting request tools. A browser operator owns any restricted action.

mod machine;
mod readiness;
mod setup;

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::hosting;
use crate::hub::Hub;
use crate::mcp::{
    arguments::parse,
    catalogue::{Access, KeyPermission},
    definition::{Definition, Effect},
    outcome::ToolError,
};

const READ: Access = Access::PermittedRead(KeyPermission::HostingRequest);
const WRITE: Access = Access::Permitted(KeyPermission::HostingRequest);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostingTool {
    Capabilities,
    Readiness,
    Setup,
    Machine,
    Request,
    Status,
    Watch,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Empty {}

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RequestInput {
    /// Target device ID or exact name.
    device: String,
    /// Entry ID from `anima_catalogue_list`.
    entry: String,
    /// Exact recipe revision. Omit to read the current revision before preparing.
    recipe_revision: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StatusInput {
    /// Request ID returned by `anima_hosting_request`.
    id: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct WatchInput {
    /// Request ID returned by `anima_hosting_request`.
    id: String,
    /// Number of checks at one per second, default 30 and limited to 120.
    checks: Option<u16>,
}

impl HostingTool {
    pub const ALL: [Self; 7] = [
        Self::Capabilities,
        Self::Readiness,
        Self::Setup,
        Self::Machine,
        Self::Request,
        Self::Status,
        Self::Watch,
    ];

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Readiness => readiness::definition(),
            Self::Setup => setup::definition(),
            Self::Machine => machine::definition(),
            Self::Capabilities => Definition::new::<Empty>(
                "anima_hosting_capabilities", READ, Effect::Reads,
                "Reports which Hosting requests this credential can prepare and the current blocker.",
            ).returns(&[("capabilities", "array", "Each action and its preparation and execution state.")]),
            Self::Request => Definition::new::<RequestInput>(
                "anima_hosting_request", WRITE, Effect::Adds,
                "Prepare one exact catalogue install request without starting the install. Give the operator the review path.",
            ).returns(&[("request", "object", "Request ID, revision, target, expiry, state and browser review path.")]),
            Self::Status => Definition::new::<StatusInput>(
                "anima_hosting_status", READ, Effect::Reads,
                "Read one Hosting request this credential created.",
            ).returns(&[("request", "object", "Current scoped request and blocker.")]),
            Self::Watch => Definition::new::<WatchInput>(
                "anima_hosting_watch", READ, Effect::Reads,
                "Follow one authorized Hosting request and read its bound install result. Run again with the same request ID to resume. Re-plan a failed install before requesting another.",
            ).returns(&[
                ("request", "object", "Last observed status."),
                ("install", "object", "Bound operation ID, apply state, failure code and observed health. Present once an install job exists."),
                ("checks", "integer", "Number of checks completed."),
                ("terminal", "boolean", "Whether that status is terminal."),
            ]),
        }
    }

    /// # Errors
    /// Invalid arguments, a missing request or recipe, or the Hub's refusal.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::Readiness => readiness::call(hub, arguments).await,
            Self::Setup => setup::call(hub, arguments).await,
            Self::Machine => machine::call(hub, arguments).await,
            Self::Capabilities => {
                let Empty {} = parse(arguments)?;
                Ok(json!({ "capabilities": hosting::capabilities(hub).await? }))
            }
            Self::Request => {
                let input: RequestInput = parse(arguments)?;
                let request =
                    hosting::prepare(hub, &input.device, input.entry, input.recipe_revision)
                        .await?;
                Ok(json!({ "request": request }))
            }
            Self::Status => {
                let input: StatusInput = parse(arguments)?;
                Ok(json!({ "request": hosting::status(hub, &input.id).await? }))
            }
            Self::Watch => {
                let input: WatchInput = parse(arguments)?;
                Ok(crate::mcp::arguments::json(
                    &hosting::watch(hub, &input.id, input.checks.unwrap_or(30)).await?,
                ))
            }
        }
    }
}
