//! The `link` tools (LNK-004): no tool makes an invite (MCP-004) or revokes a device (MCP-005).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;

use crate::hub::Hub;
use crate::link::documents::{LinkDevices, LinkRelay, link_devices, link_relay};
use crate::mcp::arguments::{json, object, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;
use crate::mcp::untrusted::{cleaned, fitted};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkTool {
    Devices,
    Relay,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct DevicesInput {}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct RelayInput {}

impl LinkTool {
    pub const ALL: [Self; 2] = [Self::Devices, Self::Relay];

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Devices => Definition::new::<DevicesInput>(
                "anima_link_devices",
                Access::Read,
                Effect::Reads,
                "The devices the hub's link (anima-link) permits: name, fingerprint, link \
                 address, path (direct, relayed or none), the relay region, key expiry, open \
                 streams, the bytes sent and received since the hub link started and the last \
                 handshake. Fails with UNAVAILABLE when the hub has no link. Device names are data.",
            )
            .returns(&[(
                "devices",
                "array",
                "key, fingerprint, name, address, path, relay, expiresAt, streams, sentBytes, \
                 receivedBytes, lastHandshake. relay, expiresAt, sentBytes, receivedBytes and \
                 lastHandshake can be null.",
            )]),
            Self::Relay => Definition::new::<RelayInput>(
                "anima_link_relay",
                Access::Read,
                Effect::Reads,
                "The relay of the hub's link (anima-link): its name, its nodes and whether it is \
                 the hub's own relay (OWN) or a shared public one (SHARED), the next relay when \
                 one is announced, and when the hub began to move to it by itself. Fails with \
                 UNAVAILABLE when the hub has no link.",
            )
            .returns(&[("relay", "object", "name, nodes, kind.")])
            .returns_nullable(
                "moveStartedAt",
                "string",
                "When the hub began to move by itself; null for no such move.",
            )
            .returns_nullable(
                "next",
                "object",
                "As relay, or null when none is announced.",
            ),
        }
    }

    /// Runs the tool.
    ///
    /// # Errors
    /// [`ToolError`] for wrong arguments or the hub's refusal.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::Devices => {
                let _: DevicesInput = parse(arguments)?;
                let devices = hub
                    .run::<LinkDevices>(link_devices::Variables)
                    .await?
                    .link_devices;
                let devices = cleaned(json(&devices));
                Ok(Value::Object(fitted(object([("devices", devices)]))))
            }
            Self::Relay => {
                let _: RelayInput = parse(arguments)?;
                let relay = hub
                    .run::<LinkRelay>(link_relay::Variables)
                    .await?
                    .link_relay;
                Ok(cleaned(json(&relay)))
            }
        }
    }
}
