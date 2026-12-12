//! Exact disposable threshold evidence and inert Hub requests.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::{
    devices::threshold::transport,
    hub::Hub,
    mcp::{
        arguments::{json, parse},
        catalogue::{Access, KeyPermission},
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

const READ: Access = Access::PermittedRead(KeyPermission::DeviceThresholdRequest);
const PREPARE: Access = Access::Permitted(KeyPermission::DeviceThresholdRequest);

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExactDevice {
    /// Exact device UUID associated with the disposable threshold profile.
    #[schemars(with = "String")]
    device_id: Uuid,
}

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Proposal {
    /// Exact enrolled device UUID.
    #[schemars(with = "String")]
    device_id: Uuid,
    /// Caller UUID to reuse for an identical proposal after a lost response.
    #[schemars(with = "String")]
    request_id: Uuid,
    /// One exact typed change. Existing rules require the revision last read.
    change: transport::Change,
}

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Request {
    /// Exact ID returned by the prepare tool.
    #[schemars(with = "String")]
    request_id: Uuid,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThresholdTool {
    List,
    Prepare,
    Status,
}

impl ThresholdTool {
    pub const ALL: [Self; 3] = [Self::List, Self::Prepare, Self::Status];

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::List => Definition::new::<ExactDevice>(
                "anima_device_threshold_list",
                READ,
                Effect::Reads,
                "Read saved CPU and memory threshold observations for one exact disposable device. Returns evidence timing and counts, open incidents, and the current mute. Requires a current grant for the target or existing operator read authority.",
            ).returns(&[
                ("deviceId", "string", "The exact requested device."),
                ("alerts", "array", "Up to two scoped rules and their saved evidence."),
            ]),
            Self::Prepare => Definition::new::<Proposal>(
                "anima_device_threshold_prepare",
                PREPARE,
                Effect::Sets,
                "Record one inert proposal for an exact device threshold. An independently signed-in Browser operator reviews and confirms any rule change. Reuse the caller UUID with identical values after a lost reply.",
            ).returns(&[
                ("id", "string", "The durable originating request ID."),
                ("state", "string", "The exact request state."),
                ("reviewPath", "string", "The Browser review path when the proposal is pending."),
            ]),
            Self::Status => Definition::new::<Request>(
                "anima_device_threshold_status",
                READ,
                Effect::Reads,
                "Read one threshold proposal or its immutable receipt using the same currently authorized originating credential. A pending proposal from a previous Hub boot is ineligible.",
            ).returns(&[
                ("id", "string", "The exact requested ID."),
                ("state", "string", "The exact saved request or receipt state."),
            ]),
        }
    }

    /// # Errors
    /// Returns an argument error or a refused, unavailable, or unmatched Hub result.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::List => {
                let target: ExactDevice = parse(arguments)?;
                Ok(json(&transport::list(hub, target.device_id).await?))
            }
            Self::Prepare => {
                let target: Proposal = parse(arguments)?;
                Ok(
                    transport::prepare(hub, (target.device_id, target.request_id), target.change)
                        .await?,
                )
            }
            Self::Status => {
                let target: Request = parse(arguments)?;
                Ok(transport::status(hub, target.request_id).await?)
            }
        }
    }
}
