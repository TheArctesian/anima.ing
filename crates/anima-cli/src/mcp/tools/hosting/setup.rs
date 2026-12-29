use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::{
    hosting::readiness::setup,
    hub::Hub,
    mcp::{
        arguments::{json, parse},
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
        "anima_hosting_setup_request",
        Access::Read,
        Effect::Reads,
        "Read one exact machine's Hosting setup and next steps for the Hub operator or machine owner. Repeat this read after the owner acts.",
    )
    .returns(&[
        ("machine", "object", "Current ordinary machine readiness observations."),
        ("steps", "array", "Setup guidance with the acting owner and an existing path of the client where available."),
    ])
    .returns_nullable("hostingLimit", "string", "Hosting takes container work only from Linux machines and Macs now: given in place of the machine owner's Compose step when the machine is known to be neither, and beside it when its operating system is unknown. The daemon's tool inventory decides first, then the Hub's device record unless it is OTHER.")
}

pub(super) async fn call(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Input = parse(arguments)?;
    Ok(json(&setup::guide(hub, &input.device).await?))
}
