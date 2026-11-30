//! `anima_screen_sharing_set_up` and `anima_screen_sharing_get` (LVS-010). The daemon makes the
//! VNC password and sends it to the hub; neither tool takes or returns it (MCP-004), and the
//! hub's own fields hold no secret.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use super::super::DeviceTool;
use crate::devices::get::resolve;
use crate::devices::screen_sharing::documents::{
    ScreenSharingSetUp, ScreenSharingStatus, screen_sharing_set_up, screen_sharing_status,
};
use crate::hub::Hub;
use crate::mcp::arguments::{json, object, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeviceInput {
    /// The device's ID or its exact name.
    device: String,
}

pub fn definition(tool: DeviceTool) -> Definition {
    if tool == DeviceTool::ScreenSharingGet {
        return Definition::new::<DeviceInput>(
            "anima_screen_sharing_get",
            Access::Read,
            Effect::Reads,
            "Shows the last screen-sharing setup of one device (state PENDING, SET, NO_SERVER \
             or FAILED, with a message for the operator) and its VNC settings: enabled, port, \
             user name, whether a credential is stored and who set it (OPERATOR or DAEMON). \
             screenSharingSetup is null when nobody asked for a setup. Never returns a password.",
        )
        .returns(&[(
            "device",
            "object",
            "id, name, screenSharingSetup (state, requestedAt, finishedAt, message; or null), \
             vnc (enabled, port, username, credentialStored, credentialSource).",
        )]);
    }
    Definition::new::<DeviceInput>(
        "anima_screen_sharing_set_up",
        Access::Login,
        Effect::Acts,
        "Asks the daemon of one Linux device to set up its VNC server (krfb) with a new random \
         password, and turns on VNC for the device with port 5900 and no user name. The daemon \
         sends the password to the hub; nobody sees or types it, and this tool never returns it. \
         Each call makes a new password. The hub refuses a device that is not Linux or has no \
         enrolled daemon. The setup is PENDING until the daemon answers on its next connection; \
         then call anima_screen_sharing_get to read SET, NO_SERVER (krfb is not installed) or \
         FAILED, with its message.",
    )
    .returns(&[(
        "setup",
        "object",
        "state (PENDING, SET, NO_SERVER, FAILED), requestedAt, finishedAt, message.",
    )])
}

/// Runs a screen-sharing tool of the `devices` set.
///
/// # Errors
/// [`ToolError`] for wrong arguments, an unknown device or the hub's refusal.
pub async fn call(
    tool: DeviceTool,
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    let input: DeviceInput = parse(arguments)?;
    let device_id = resolve(hub, &input.device).await?;
    if tool == DeviceTool::ScreenSharingGet {
        let device = hub
            .run::<ScreenSharingStatus>(screen_sharing_status::Variables { id: device_id })
            .await?
            .device
            .ok_or_else(|| {
                ToolError::Refused(
                    "The hub found no such device. Call anima_devices_search to find it."
                        .to_owned(),
                )
            })?;
        return Ok(Value::Object(object([("device", json(&device))])));
    }
    let setup = hub
        .run::<ScreenSharingSetUp>(screen_sharing_set_up::Variables { device_id })
        .await?
        .set_up_screen_sharing;
    Ok(Value::Object(object([("setup", json(&setup))])))
}
