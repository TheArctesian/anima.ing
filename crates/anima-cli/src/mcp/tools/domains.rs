mod ingress;
mod wildcard;

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    domains::{self, Provider, dns::tools::DnsTool},
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::{Access, KeyPermission},
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomainTool {
    Connect,
    Zones,
    Status,
    Ingress,
    Inspect,
    Plan,
    /// The connected DNS accounts (HOST-076).
    Dns(DnsTool),
}

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ConnectInput {
    /// Omit for manual DNS. The operator connects Cloudflare with `anima domain account connect`.
    #[serde(default)]
    provider: Provider,
    /// An exact proposed DNS zone. The operator supplies it during review if omitted.
    zone: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StatusInput {
    /// The opaque request ID returned by `anima_domain_connect`.
    id: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct ZonesInput {}

const CONNECTION: &str = "The opaque request ID and expiry, same-origin browser review path, exact \
     proposed and selected zones, state, and any observed provider or verification facts. \
     A confirmed manual zone remains PENDING_DNS_PROOF.";

impl DomainTool {
    pub const ALL: [Self; 12] = [
        Self::Connect,
        Self::Zones,
        Self::Status,
        Self::Ingress,
        Self::Inspect,
        Self::Plan,
        Self::Dns(DnsTool::Accounts),
        Self::Dns(DnsTool::Domains),
        Self::Dns(DnsTool::Records),
        Self::Dns(DnsTool::Prepare),
        Self::Dns(DnsTool::Changes),
        Self::Dns(DnsTool::Change),
    ];

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Connect => Definition::new::<ConnectInput>(
                "anima_domain_connect",
                Access::Permitted(KeyPermission::HostingDomainRequest),
                Effect::Adds,
                "Prepare a Hosting domain connection. Give the operator the browser review path so \
                 they can select the exact zone. This only creates a review request. It performs no \
                 provider or DNS operation. Next: anima_domain_status.",
            )
            .returns(&[("connection", "object", CONNECTION)]),
            Self::Zones => Definition::new::<ZonesInput>(
                "anima_domain_zones",
                Access::PermittedRead(KeyPermission::HostingDomainRequest),
                Effect::Reads,
                "List confirmed zones visible to the current credential. Manual zones wait for DNS proof.",
            )
            .returns(&[("zones", "array", CONNECTION)]),
            Self::Status => Definition::new::<StatusInput>(
                "anima_domain_status",
                Access::PermittedRead(KeyPermission::HostingDomainRequest),
                Effect::Reads,
                "Read the current status of a Hosting domain connection request. An unknown or \
                 foreign request has no result.",
            )
            .returns_nullable("connection", "object", CONNECTION),
            Self::Ingress => ingress::prepare_definition(),
            Self::Inspect => ingress::inspect_definition(),
            Self::Plan => wildcard::definition(),
            Self::Dns(tool) => tool.definition(),
        }
    }

    /// # Errors
    /// Wrong arguments or a refusal from the Hub.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::Connect => {
                let input: ConnectInput = parse(arguments)?;
                let connection = domains::connect(hub, input.provider, input.zone).await?;
                Ok(json!({ "connection": connection }))
            }
            Self::Zones => {
                let _: ZonesInput = parse(arguments)?;
                Ok(json!({ "zones": domains::zones(hub).await? }))
            }
            Self::Status => {
                let input: StatusInput = parse(arguments)?;
                Ok(json!({ "connection": domains::status(hub, input.id).await? }))
            }
            Self::Ingress => ingress::prepare(hub, arguments).await,
            Self::Inspect => ingress::inspect(hub, arguments).await,
            Self::Plan => wildcard::read(hub, arguments).await,
            Self::Dns(tool) => tool.call(hub, arguments).await,
        }
    }
}
