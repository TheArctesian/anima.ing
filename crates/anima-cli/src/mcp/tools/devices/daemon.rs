//! The tools that set what the daemon of one device does or waits for.

pub mod keep_awake;
pub mod need;
pub mod screen_sharing;

use rmcp::model::JsonObject;
use serde_json::Value;

use super::DeviceTool;
use crate::hub::Hub;
use crate::mcp::outcome::ToolError;

pub async fn call(
    tool: DeviceTool,
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    match tool {
        DeviceTool::DaemonNeedSet => need::set(hub, arguments).await,
        DeviceTool::KeepAwakeSet => keep_awake::set(hub, arguments).await,
        other => screen_sharing::call(other, hub, arguments).await,
    }
}
