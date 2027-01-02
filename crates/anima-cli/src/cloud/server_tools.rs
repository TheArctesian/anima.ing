//! The tools for servers in the person's own cloud accounts (CVM-030). No tool takes or returns a
//! credential, so none connects an account (MCP-004).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::account::{self, found, offer::Offer};
use super::documents::{
    CloudAccounts, CloudServerDelete, CloudServers, cloud_accounts, cloud_server_delete,
    cloud_servers,
};
use super::server::{self, End, Order};
use super::several_tools::SeveralTool;
use crate::hub::Hub;
use crate::mcp::arguments::{confirmed, json, object, parse};
use crate::mcp::catalogue::{Access, KeyPermission};
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudServerTool {
    Accounts,
    Options,
    List,
    Found,
    Create,
    Delete,
    Several(SeveralTool),
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct NoInput {}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct FoundInput {
    /// The account's id or exact label.
    account: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct OptionsInput {
    /// The account's id or exact label.
    account: String,
    /// The id of a location: adds its types with prices, and its images.
    location: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreateInput {
    /// The account's id or exact label.
    account: String,
    /// 1 to 63 small letters, digits and hyphens. The device gets this name too.
    name: String,
    /// The id of a location of `anima_cloud_account_options`.
    location: String,
    /// The id of an image of that location.
    image: String,
    /// The id of a type of that location. Leave it out only for a provider with sizedByHand.
    #[serde(rename = "type")]
    kind: Option<String>,
    /// Only for a provider with sizedByHand (Proxmox).
    size: Option<SizeInput>,
    /// Ids of SSH keys of the account.
    #[serde(default)]
    ssh_keys: Vec<String>,
    /// The hub deletes the server with its disk after this many hours, 1 to 8760.
    delete_after_hours: Option<i64>,
    /// The hub deletes it after this many idle minutes, 30 to 4320: under 5 percent of the
    /// processor and no session, job or agent. A server that waits for visitors is idle too.
    idle_minutes: Option<i64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct SizeInput {
    pub cores: i64,
    pub memory_mb: i64,
    pub disk_gb: i64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct DeleteInput {
    /// The server's id or exact name.
    server: String,
    /// The server's exact name, as the operator confirmed it.
    confirm: String,
}

pub(super) const READS: Access = Access::PermittedRead(KeyPermission::CloudServers);
pub(super) const CHANGES: Access = Access::Permitted(KeyPermission::CloudServers);

impl CloudServerTool {
    pub const ALL: [Self; 10] = [
        Self::Accounts,
        Self::Options,
        Self::List,
        Self::Found,
        Self::Create,
        Self::Delete,
        Self::Several(SeveralTool::Plan),
        Self::Several(SeveralTool::Create),
        Self::Several(SeveralTool::Order),
        Self::Several(SeveralTool::Retry),
    ];

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::Accounts => accounts_definition(),
            Self::Options => options_definition(),
            Self::List => list_definition(),
            Self::Found => found_definition(),
            Self::Create => create_definition(),
            Self::Delete => delete_definition(),
            Self::Several(tool) => tool.definition(),
        }
    }

    /// # Errors
    /// [`ToolError`] for wrong arguments, or a refusal of the hub or the provider.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::Accounts => {
                parse::<NoInput>(arguments)?;
                let answer = hub.run::<CloudAccounts>(cloud_accounts::Variables).await?;
                Ok(json!({ "accounts": answer.cloud_accounts }))
            }
            Self::Options => {
                let input: OptionsInput = parse(arguments)?;
                let account = account::find(hub, Some(&input.account)).await?;
                Ok(json(
                    &Offer::read(hub, &account.id, input.location.as_deref()).await?,
                ))
            }
            Self::List => {
                parse::<NoInput>(arguments)?;
                let answer = hub.run::<CloudServers>(cloud_servers::Variables).await?;
                Ok(json!({ "servers": answer.cloud_servers }))
            }
            Self::Found => {
                let input: FoundInput = parse(arguments)?;
                let account = account::find(hub, Some(&input.account)).await?;
                Ok(json!({ "servers": found::read(hub, account.id).await? }))
            }
            Self::Create => create(hub, arguments).await,
            Self::Delete => delete(hub, arguments).await,
            Self::Several(tool) => tool.call(hub, arguments).await,
        }
    }
}

fn accounts_definition() -> Definition {
    Definition::new::<NoInput>(
        "anima_cloud_accounts",
        READS,
        Effect::Reads,
        "Lists the operator's own cloud accounts (Hetzner, DigitalOcean, Vultr, AWS, Azure, \
         Google Cloud, OVHcloud, Proxmox) that this hub can make servers in. Only the operator connects one, in Anima.ing \
         or with `anima cloud account connect`; never ask for a credential.",
    )
    .returns(&[(
        "accounts",
        "array",
        "id, label, state (CONNECTED or FAILING), fault, provider with sizedByHand, currency, \
         monthlyLimit, monthlyCost, unpricedServers (not in monthlyCost) and mostServers. Only the \
         operator changes a limit.",
    )])
}

fn options_definition() -> Definition {
    Definition::new::<OptionsInput>(
        "anima_cloud_account_options",
        READS,
        Effect::Reads,
        "Shows what a cloud account can make now. Call it first without a location for the \
         locations and SSH keys, then with one for its types, prices and images.",
    )
    .returns(&[
        (
            "currency",
            "string",
            "ISO code of the prices; empty when the provider has none.",
        ),
        ("locations", "array", "id and name."),
        (
            "types",
            "array",
            "id, cores, memoryMb, diskGb, and the hourly and monthly price before tax that the \
             provider says.",
        ),
        ("images", "array", "id and name."),
        ("sshKeys", "array", "id and name."),
    ])
}

fn list_definition() -> Definition {
    Definition::new::<NoInput>(
        "anima_cloud_servers",
        READS,
        Effect::Reads,
        "Lists the servers that Anima.ing made or the operator imported in the operator's cloud \
         accounts. Use it to follow \
         a new one: CREATING, JOINING, then JOINED with its device, or FAILED with the fault. A \
         FAILED server can still cost money. For one with takesInstall, only the operator gets a \
         new install code, with `anima cloud server import`: never ask for the code.",
    )
    .returns(&[(
        "servers",
        "array",
        "id, name, providerName, providerId, imported, type, location, state, fault, \
         takesInstall, device, account, monthly price, deleteAt, idleMinutes, endFault.",
    )])
}

fn found_definition() -> Definition {
    Definition::new::<FoundInput>(
        "anima_cloud_found_servers",
        READS,
        Effect::Reads,
        "Lists the servers that a cloud account has at its provider and that are not in \
         Anima.ing. Only the operator imports one, in Anima.ing or with \
         `anima cloud server import`: its install code is a secret; never ask for it.",
    )
    .returns(&[(
        "servers",
        "array",
        "id at the provider, name, suggestedName, type, location, state (STARTING, RUNNING, OFF \
         or OTHER), address, and the device that has this address already.",
    )])
}

fn create_definition() -> Definition {
    Definition::new::<CreateInput>(
        "anima_cloud_server_create",
        CHANGES,
        Effect::Adds,
        "Rents one server in the operator's own cloud account; for several of one kind use \
         anima_cloud_servers_plan. It installs Anima.ing and becomes a \
         device in some minutes. It costs the operator money until it is deleted: before you call \
         this, tell the operator the type, the location and the price from \
         anima_cloud_account_options, and get a yes. For work that ends, give deleteAfterHours \
         or idleMinutes: only the operator can change them later. The hub refuses a server that \
         passes a limit of the account; do not work around it. Call it once; follow it with \
         anima_cloud_servers. After an error, look there before you try again.",
    )
    .returns(&[(
        "server",
        "object",
        "id, name, type, location, state, account, monthly price, deleteAt, idleMinutes.",
    )])
}

fn delete_definition() -> Definition {
    Definition::new::<DeleteInput>(
        "anima_cloud_server_delete",
        CHANGES,
        Effect::Removes,
        "Deletes a server that Anima.ing made, with its disk, at the provider, and removes its \
         device. It cannot be undone. The hub refuses an imported server: only the operator deletes \
         that. `confirm` must be its exact name.",
    )
    .returns(&[("deleted", "string", "The deleted server's id.")])
}

async fn create(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: CreateInput = parse(arguments)?;
    let account = account::find(hub, Some(&input.account)).await?;
    let order = Order {
        name: input.name,
        location: input.location,
        image: input.image,
        kind: input.kind,
        cores: input.size.as_ref().map(|size| size.cores),
        memory_mb: input.size.as_ref().map(|size| size.memory_mb),
        disk_gb: input.size.as_ref().map(|size| size.disk_gb),
        ssh_keys: input.ssh_keys,
        end: End {
            delete_after_hours: input.delete_after_hours,
            idle_minutes: input.idle_minutes,
        },
    };
    let server = order.send(hub, account.id).await?;
    Ok(Value::Object(object([("server", json(&server))])))
}

async fn delete(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: DeleteInput = parse(arguments)?;
    let server = server::find(hub, &input.server).await?;
    confirmed(&input.confirm, &server.name, "server")?;
    let variables = cloud_server_delete::Variables {
        id: server.id,
        confirm: input.confirm,
    };
    let deleted = hub.run::<CloudServerDelete>(variables).await?;
    Ok(Value::Object(object([(
        "deleted",
        json!(deleted.delete_cloud_server),
    )])))
}
