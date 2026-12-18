//! The read of daemon updates (R-900 item 3; ROL-006, ROL-046; K8 Section 8.4). The rollout
//! mutations have no tool: they change each machine of the fleet at once (cli-mcp-plan Section 7).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::hub::Hub;
use crate::mcp::arguments::{json, object, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;
use crate::updates::documents::{
    DeviceUpdateStatus, UpdateStatus, device_update_status, update_status,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateTool {
    Status,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StatusInput {
    /// A device's id: the update of its daemon only. Absent: the Updates group of the hub.
    device_id: Option<String>,
}

impl UpdateTool {
    pub const ALL: [Self; 1] = [Self::Status];

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Status => Definition::new::<StatusInput>(
                "anima_update_status",
                Access::Read,
                Effect::Reads,
                "The updates of the daemons: the version of the hub, the daemon releases that it \
                 holds, the versions in use, the rollout in progress, the automatic setting and the \
                 newest read of the release host, with each release that a machine runs or keeps \
                 as its previous version and that the release host does not have. With deviceId: the update state of that device's \
                 daemon (told version, tries, held). A person starts, pauses, stops and rolls back a \
                 rollout with `anima update`; no tool does.",
            )
            .returns(&[
                ("updates", "object", "The Updates group, without deviceId."),
                ("device", "object", "The device and its update, with deviceId."),
            ]),
        }
    }

    /// # Errors
    /// The hub's refusal, or an argument that is not valid.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::Status => status(hub, arguments).await,
        }
    }
}

async fn status(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: StatusInput = parse(arguments)?;
    let Some(id) = input.device_id else {
        let updates = hub
            .run::<UpdateStatus>(update_status::Variables {})
            .await?
            .updates;
        return Ok(Value::Object(object([("updates", json(&updates))])));
    };
    let device = hub
        .run::<DeviceUpdateStatus>(device_update_status::Variables { id })
        .await?
        .device;
    Ok(Value::Object(object([("device", json(&device))])))
}
