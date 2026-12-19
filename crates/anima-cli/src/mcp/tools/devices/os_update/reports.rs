//! The read-only tools of the reports of Anima OS (R-905, AOS-034, MCP-006): the OS devices of the
//! fleet, and the update history of one device. No tool turns the automatic switch: that is a
//! trust decision, which stays with a person in the app or `anima` (cli-mcp-plan Section 7).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::super::read::Nothing;
use crate::{
    devices::{get::resolve, os_update::reports},
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct HistoryInput {
    /// The device's id or exact name.
    device: String,
}

pub fn list_definition() -> Definition {
    Definition::new::<Nothing>(
        "anima_device_os_update_list",
        Access::Read,
        Effect::Reads,
        "The Anima OS devices of the fleet, by name. For each: its id, name, expectedOfflineUntil \
         (the time until which it restarts; null otherwise) and osUpdate: release and staged (14 \
         digits, the UTC time of the release; staged is the release that waits), channel, \
         checkedAt (null: not checked yet), boot (CURRENT, FALLBACK or UNKNOWN; UNKNOWN is never \
         healthy), hubConfirmed, last (version, result, at), unattended (enabled: the automatic \
         switch; window; waitingOn kinds), restart (reason, deadline) and receivedAt. A member \
         that the device does not report is null. Next: anima_device_os_update_history.",
    )
    .returns(&[
        ("devices", "array", "The OS devices with their reports."),
        (
            "releases",
            "integer",
            "How many installed releases the fleet runs.",
        ),
        (
            "oldestRelease",
            "string",
            "The oldest installed release when the fleet runs more than one; null otherwise.",
        ),
    ])
}

pub fn history_definition() -> Definition {
    Definition::new::<HistoryInput>(
        "anima_device_os_update_history",
        Access::Read,
        Effect::Reads,
        "The update history of one Anima OS device, newest first, at most 20 entries: at (when \
         the device reached the result, by its clock), version, result (CURRENT, ROLLED_BACK, \
         REFUSED, HELD or FAILED), previous (the release before it; null when unknown) and \
         recordedAt. Empty for a device with none.",
    )
    .returns(&[
        ("device", "string", "The device's name."),
        ("history", "array", "The entries, newest first."),
    ])
}

pub async fn list(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let Nothing {} = parse(arguments)?;
    let fleet = reports::fleet(hub).await?;
    Ok(json!({
        "devices": fleet.devices,
        "releases": fleet.releases,
        "oldestRelease": fleet.oldest_release,
    }))
}

pub async fn history(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: HistoryInput = parse(arguments)?;
    let id = resolve(hub, &input.device).await?;
    let device = reports::history(hub, id, reports::HISTORY_ENTRIES).await?;
    Ok(json!({ "device": device.name, "history": device.os_update_history }))
}
