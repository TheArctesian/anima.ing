//! `anima_device_os_update` (OS5-R1) and the read-only tools of the reports of Anima OS (R-905).

mod reports;

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::DeviceTool;
use crate::{
    devices::{
        get::resolve,
        os_update::{
            DeviceOsUpdate, RequestDeviceOsUpdate, device_os_update, request_device_os_update,
        },
    },
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Default, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
enum Action {
    #[default]
    Status,
    Check,
    Download,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Input {
    device: String,
    #[serde(default)]
    action: Action,
}

/// The definition of `tool`: `anima_device_os_update` or one of the read-only [`reports`].
pub fn definition_of(tool: DeviceTool) -> Definition {
    match tool {
        DeviceTool::OsUpdateList => reports::list_definition(),
        DeviceTool::OsUpdateHistory => reports::history_definition(),
        _ => definition(),
    }
}

/// The call of `tool`.
///
/// # Errors
/// [`ToolError`] for wrong arguments or the hub's refusal.
pub async fn call_of(
    tool: DeviceTool,
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    match tool {
        DeviceTool::OsUpdateList => reports::list(hub, arguments).await,
        DeviceTool::OsUpdateHistory => reports::history(hub, arguments).await,
        _ => call(hub, arguments).await,
    }
}

fn definition() -> Definition {
    Definition::new::<Input>(
        "anima_device_os_update",
        Access::Login,
        Effect::Sets,
        "Read Anima OS update status, check the signed release feed or stage an update. Uses authenticated Anima Link or the configured legacy connection. Downloads continue on the device after disconnecting. Activation, restart scheduling and rollback require confirmation in the app or CLI.",
    ).returns(&[("update", "object", "Current update state or a requested acknowledgement; a request is not completion.")])
}

async fn call(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Input = parse(arguments)?;
    let device_id = resolve(hub, &input.device).await?;
    let action = match input.action {
        Action::Status => None,
        Action::Check => Some(request_device_os_update::OsUpdateAction::CHECK),
        Action::Download => Some(request_device_os_update::OsUpdateAction::DOWNLOAD),
    };
    let update = if let Some(action) = action {
        let answer = hub
            .run::<RequestDeviceOsUpdate>(request_device_os_update::Variables {
                device_id,
                action,
                confirmed: false,
                review_revision: None,
            })
            .await?;
        json!({"requested":answer.request_device_os_update})
    } else {
        hub.run::<DeviceOsUpdate>(device_os_update::Variables { device_id })
            .await?
            .device_os_update
    };
    Ok(json!({"update":update}))
}
