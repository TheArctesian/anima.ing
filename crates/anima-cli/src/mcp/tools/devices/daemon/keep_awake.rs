//! `anima_device_keep_awake_set`: it takes no secret and makes no trust decision.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::devices::get::resolve;
use crate::devices::keep_awake::{Mode, set as set_mode};
use crate::hub::Hub;
use crate::mcp::arguments::{json, object, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;

/// When the computer stays awake.
#[derive(Clone, Copy, Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModeInput {
    Never,
    /// While the computer has mains power.
    OnMains,
    /// Also on its battery.
    Always,
    /// `ON_MAINS` for a device that hosts applications, else NEVER.
    Default,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetInput {
    /// The device's ID or its exact name.
    device: String,
    mode: ModeInput,
}

pub fn definition() -> Definition {
    Definition::new::<SetInput>(
        "anima_device_keep_awake_set",
        Access::Login,
        Effect::Sets,
        "Sets when the Anima daemon of one device keeps its computer awake: NEVER, ON_MAINS, \
         ALWAYS, or DEFAULT (ON_MAINS for a device that hosts applications, else NEVER). It \
         holds only idle sleep: the display can sleep, and a laptop still sleeps when its lid \
         closes. The daemon follows it after its next batch. anima_device_get shows the \
         setting as keepAwake.",
    )
    .returns(&[(
        "keepAwake",
        "object",
        "chosen (null: the default), effective, state (what the daemon said last: HELD, \
         HELD_IDLE, OFF, ON_BATTERY, POWER_UNKNOWN, UNAVAILABLE, UNSUPPORTED; null: the \
         daemon does not take the setting).",
    )])
}

pub async fn set(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: SetInput = parse(arguments)?;
    let device_id = resolve(hub, &input.device).await?;
    let mode = match input.mode {
        ModeInput::Never => Mode::Never,
        ModeInput::OnMains => Mode::OnMains,
        ModeInput::Always => Mode::Always,
        ModeInput::Default => Mode::Default,
    };
    let setting = set_mode(hub, device_id, mode).await?;
    Ok(Value::Object(object([("keepAwake", json(&setting))])))
}
