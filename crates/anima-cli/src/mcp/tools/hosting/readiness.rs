use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    hosting::readiness,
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
struct Input {
    /// The exact machine ID or name.
    device: String,
}

pub(super) fn definition() -> Definition {
    Definition::new::<Input>(
        "anima_hosting_readiness",
        Access::Read,
        Effect::Reads,
        "Read one machine's monitored state, saved SSH setup, observed Docker access and recent Compose advertisement. Each source can be unavailable independently. Execution has its own authorization and policy checks.",
    )
    .returns(&[("readiness", "object", "The machine identity, the operating system of its Hub device record, monitored state and staleness, SSH setup flags, work controls, and independent Docker, Compose, daemon version and tool probe observations; the tool probe has the operating system that the daemon reported. The separate version check shows a version only for daemon reports the Hub has not marked stale. Beside a stale version (DAEMON_STALE), daemonNeed names what the daemon waits for from a person at the machine (KEYCHAIN: allow it in the macOS Keychain); otherwise it is null.")])
}

pub(super) async fn call(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Input = parse(arguments)?;
    Ok(json!({ "readiness": readiness::read(hub, &input.device).await? }))
}
