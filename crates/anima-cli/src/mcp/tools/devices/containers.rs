//! Docker reads of a device (HOST-001, HOST-013, HOST-019 to HOST-021) and the skip of one update
//! (HOST-056). No tool returns a
//! container's log or details: a log, a command or a label can hold a secret (MCP-004, HOST-017).

mod actions;
mod prune_plan;
mod skips;
mod volume;

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::containers::list::{fetch, usage};
use crate::containers::{networks, storage, updates};
use crate::hub::Hub;
use crate::mcp::arguments::{json, object, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;
use crate::mcp::tools::devices::DeviceTool;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ContainerListInput {
    /// The device's id or exact name.
    device: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ContainerInventoryInput {
    /// The device's id or exact name.
    device: String,
    /// Return identity and the latest CPU and memory observation only.
    #[serde(default)]
    usage: bool,
}

/// The definition of a container tool.
pub fn definition_of(tool: DeviceTool) -> Definition {
    match tool {
        DeviceTool::ContainerStorage => storage_definition(),
        DeviceTool::ContainerVolume => volume::definition(),
        DeviceTool::ContainerPrunePlan => prune_plan::definition(),
        DeviceTool::ContainerNetworks => networks_definition(),
        DeviceTool::ContainerUpdates => updates_definition(),
        DeviceTool::ContainerAction => actions::queue_definition(),
        DeviceTool::ContainerActionStatus => actions::status_definition(),
        DeviceTool::ContainerUpdateSkip => skips::skip_definition(),
        DeviceTool::ContainerUpdateUnskip => skips::unskip_definition(),
        DeviceTool::ContainerUpdateSkips => skips::list_definition(),
        _ => definition(),
    }
}

/// Runs a container tool.
///
/// # Errors
/// [`ToolError`] for wrong arguments or the hub's refusal.
pub async fn call(
    tool: DeviceTool,
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    match tool {
        DeviceTool::ContainerStorage => storage(hub, arguments).await,
        DeviceTool::ContainerVolume => volume::call(hub, arguments).await,
        DeviceTool::ContainerPrunePlan => prune_plan::call(hub, arguments).await,
        DeviceTool::ContainerNetworks => networks(hub, arguments).await,
        DeviceTool::ContainerUpdates => updates(hub, arguments).await,
        DeviceTool::ContainerAction => actions::queue(hub, arguments).await,
        DeviceTool::ContainerActionStatus => actions::status(hub, arguments).await,
        DeviceTool::ContainerUpdateSkip => skips::skip(hub, arguments).await,
        DeviceTool::ContainerUpdateUnskip => skips::unskip(hub, arguments).await,
        DeviceTool::ContainerUpdateSkips => skips::list(hub, arguments).await,
        _ => list(hub, arguments).await,
    }
}

fn definition() -> Definition {
    Definition::new::<ContainerInventoryInput>(
        "anima_container_list",
        Access::Read,
        Effect::Reads,
        "The Docker containers of one device, running or not, read now by the hub over SSH: \
         name, image, state, status text, health, ports, Compose project and the one state \
         of that project. It changes nothing on the device. A device with no SSH credential in Anima, or with no Docker, \
         is refused with the reason. The log and the details of a container are not available \
         to agents: the operator reads them with `anima containers logs` and `anima \
         containers inspect`. Next: anima_container_storage.",
    )
    .returns(&[
        (
            "containers",
            "array",
            "One entry per container, newest first: id, name, image, state (RUNNING, EXITED, \
             RESTARTING, PAUSED, CREATED, REMOVING, DEAD or UNKNOWN), status, health (HEALTHY, \
             UNHEALTHY, STARTING or NONE), ports as Docker reports them, createdAt, \
             composeProject, composeService, \
             composeProjectState (RUNNING, UNHEALTHY, PARTLY_RUNNING, FAILING, PAUSED, STOPPED \
             or UNKNOWN; null with no project), composeWorkingDir and composeFiles (where \
             Compose found the project: paths on the device, read only). With usage=true, the \
             entries instead contain id, name and usage (cpuPercent, memoryBytes, memoryLimitBytes, \
             at). A null usage means there is no current observation. Null CPU or limit means that \
             value was unavailable in the current observation.",
        ),
        ("count", "integer", "How many containers are listed."),
    ])
}

async fn list(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: ContainerInventoryInput = parse(arguments)?;
    let (rows, count) = if input.usage {
        let found = usage::fetch(hub, &input.device).await?;
        (json(&found), found.len())
    } else {
        let found = fetch(hub, &input.device).await?;
        (json(&found), found.len())
    };
    Ok(Value::Object(object([
        ("containers", rows),
        ("count", json!(count)),
    ])))
}

fn storage_definition() -> Definition {
    Definition::new::<ContainerListInput>(
        "anima_container_storage",
        Access::Read,
        Effect::Reads,
        "Docker disk usage, images and volumes of one device, read now by the hub over SSH, \
         with Docker's reported sizes and reclaimable estimates. \
         It changes nothing on the device and removes nothing. Docker measures each volume, \
         so the read can take up to 30 seconds. A device with no SSH credential in Anima, or \
         with no Docker, is refused with the reason. Next: anima_container_networks.",
    )
    .returns(&[
        (
            "images",
            "array",
            "One entry per image: id, repository, tag, size, sharedSize, uniqueSize, created, \
             containerCount, containers. A size is the text of Docker, for example 13.6MB.",
        ),
        (
            "volumes",
            "array",
            "One entry per volume: name, driver, size, containerCount, containers.",
        ),
        (
            "usage",
            "array",
            "Each category Docker reports: type, totalCount, activeCount, size and reclaimable. \
             The last two are Docker's rounded text, with its units.",
        ),
        (
            "usageByType",
            "object",
            "images, containers, localVolumes and buildCache. Each holds totalCount, \
             activeCount, size and reclaimable, or null when Docker gave no row. A missing \
             size or reclaimable estimate is null. A reported zero is kept.",
        ),
    ])
}

async fn storage(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: ContainerListInput = parse(arguments)?;
    let found = storage::fetch(hub, &input.device).await?;
    Ok(json(&storage::Report::new(&found)))
}

fn networks_definition() -> Definition {
    Definition::new::<ContainerListInput>(
        "anima_container_networks",
        Access::Read,
        Effect::Reads,
        "The Docker networks of one device, read now by the hub over SSH, each with the \
         containers on it. It changes nothing on the device. A device with no SSH credential \
         in Anima, or with no Docker, is refused with the reason. Next: anima_container_updates.",
    )
    .returns(&[
        (
            "networks",
            "array",
            "One entry per network: id, name, driver, scope, internal and the names of its member containers on this device.",
        ),
        ("count", "integer", "How many networks are listed."),
    ])
}

async fn networks(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: ContainerListInput = parse(arguments)?;
    let found = networks::fetch(hub, &input.device).await?;
    Ok(Value::Object(object([
        ("networks", json(&found)),
        ("count", json!(found.len())),
    ])))
}

fn updates_definition() -> Definition {
    Definition::new::<ContainerListInput>(
        "anima_container_updates",
        Access::Read,
        Effect::Reads,
        "Whether a newer image exists for each Docker container of one device: the hub reads \
         over SSH the digest that the device has for the tag of each image, and asks the \
         public registry of the image (Docker Hub, ghcr.io, quay.io, mcr.microsoft.com) for \
         the digest of that tag now, with no account. It changes nothing on the device and \
         pulls or updates nothing. The read can take up to 40 seconds. A device with no SSH \
         credential in Anima, or with no Docker, is refused with the reason. Next: \
         anima_device_get, or anima_container_update_skip to skip one newer image.",
    )
    .returns(&[
        (
            "updates",
            "array",
            "One entry per container: containerId, container, image, state (UP_TO_DATE, \
             NEWER_IMAGE, SKIPPED (a newer image skipped with anima_container_update_skip) or \
             NOT_KNOWN), reason (null, or PINNED_DIGEST, OTHER_REGISTRY, \
             NO_NAME, NO_LOCAL_DIGEST, NOT_AT_REGISTRY, REGISTRY_NOT_READ), localDigest, \
             registryDigest.",
        ),
        (
            "newer",
            "integer",
            "How many containers have the state NEWER_IMAGE.",
        ),
    ])
}

async fn updates(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: ContainerListInput = parse(arguments)?;
    let found = updates::fetch(hub, &input.device).await?;
    let newer = found
        .iter()
        .filter(|update| {
            matches!(
                update.state,
                crate::containers::documents::container_update_list::ContainerImageUpdateState::NEWER_IMAGE
            )
        })
        .count();
    Ok(Value::Object(object([
        ("updates", json(&found)),
        ("newer", json!(newer)),
    ])))
}
