//! HOST-047; an agent may install an entry of the tested catalogue (R-234), never a shell (OD-HOST-54).
//! AOS-051: the read list of the GPU hardware profiles of Anima OS.

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::super::DeviceTool;
use super::catalogue_overrides;
use crate::catalogue::{install, list, profiles, show};
use crate::hosting;
use crate::hub::Hub;
use crate::mcp::arguments::{json, object, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ProfilesInput {}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShowInput {
    /// The identifier of the entry, as `anima_catalogue_list` gives it.
    id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct InstallInput {
    /// The identifier of the entry, as `anima_catalogue_list` gives it.
    id: String,
    /// The device's id or exact name.
    device: String,
    /// The digest of the image (`sha256:...`, from `anima_catalogue_show`): a generated entry is
    /// installed only when the request names it.
    #[serde(default)]
    digest: Option<String>,
    /// Prepare a default install for separate operator review instead of asking to execute.
    #[serde(default)]
    request: bool,
    /// Exact recipe revision from the plan. Use only with request; omit to read the current revision.
    recipe_revision: Option<String>,
}

/// The definition of a catalogue tool.
pub fn definition_of(tool: DeviceTool) -> Definition {
    match tool {
        DeviceTool::CatalogueShow => show_definition(),
        DeviceTool::CatalogueInstall => install_definition(),
        DeviceTool::CatalogueProfiles => profiles_definition(),
        DeviceTool::CataloguePlan => catalogue_overrides::plan_definition(),
        DeviceTool::CatalogueApply => catalogue_overrides::apply_definition(),
        DeviceTool::CatalogueOverrideStatus => catalogue_overrides::status_definition(),
        _ => list_definition(),
    }
}

/// Runs a catalogue tool.
///
/// # Errors
/// [`ToolError`] for wrong arguments or the hub's refusal.
pub async fn call(
    tool: DeviceTool,
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    match tool {
        DeviceTool::CatalogueShow => show_entry(hub, arguments).await,
        DeviceTool::CatalogueInstall => install_entry(hub, arguments).await,
        DeviceTool::CatalogueProfiles => list_profiles(hub, arguments).await,
        DeviceTool::CataloguePlan => catalogue_overrides::read_plan(hub, arguments).await,
        DeviceTool::CatalogueApply => catalogue_overrides::prepare(hub, arguments).await,
        DeviceTool::CatalogueOverrideStatus => catalogue_overrides::status(hub, arguments).await,
        _ => list_entries(hub, arguments).await,
    }
}

fn list_definition() -> Definition {
    Definition::new::<list::ListArgs>(
        "anima_catalogue_list",
        Access::Read,
        Effect::Reads,
        "The entries of the catalogue of applications that ships with Anima: each recipe that \
         passed the static test of the hub. No machine is reached. lastMachineTest null means \
         that the entry is not tested on a machine. Query, tier, class and an exact tag can be \
         combined. A listed recipe still has its own install requirements. Next: anima_catalogue_show.",
    )
    .returns(&[
        ("count", "integer", "How many entries are listed."),
        (
            "entries",
            "array",
            "One entry each: id, name, kind (APPLICATION or DATABASE), class (APPLICATION or \
             SHELL: a shell needs a password made on the machine, gets no public route and only \
             a person in the Anima app in a web browser installs it), tier (TESTED by Anima or GENERATED from the data of a \
             publisher), version, tags, marks (NETWORK_PORT, ENGINE_SOCKET, HOST_NETWORK, \
             DEVICE), lastMachineTest (a day, or null: not tested on a machine), pinned (the day \
             of the last pin of the images), digests, networkPorts, streams, optionalParts, and \
             install (refusal, reason and needsOpenToNetwork).",
        ),
    ])
}

async fn list_entries(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let filters: list::ListArgs = parse(arguments)?;
    let found = list::fetch(hub, &filters).await?;
    Ok(Value::Object(object([
        ("count", json!(found.len())),
        ("entries", json(&found)),
    ])))
}

fn show_definition() -> Definition {
    Definition::new::<ShowInput>(
        "anima_catalogue_show",
        Access::Read,
        Effect::Reads,
        "One entry of the catalogue: its fields, why the hub does not install it now, the \
         names of its environment variables (never a value) and its Compose file. No machine \
         is reached. Next: anima_catalogue_install.",
    )
    .returns(&[
        (
            "entry",
            "object",
            "The fields of anima_catalogue_list, and description, author, iconUrl, \
             documentationUrl, networkPorts (port and protocols), origin (publisher and read, \
             null for a tested entry), reviewedBy and reviewedOn (the person who reviewed a \
             generated entry and the day; null when no person did), streams (port and protocols), optionalParts (kind, path, \
             on, needsMachineSetting), digests, install (refusal, reason, needsOpenToNetwork), \
             environmentVariables (names only), needs (memoryMib, diskGib, gpu NONE, OPTIONAL or \
             REQUIRED, gpuMemoryMib; null when nobody read them), paidHosting (license, \
             allowed, note, read; null when nobody read the licence, which counts as not \
             allowed on Anima Cloud), gpuForms (cuda, rocm: the GPU forms of the recipe, \
             which need the machine setting Graphics processors; empty for none) and signIn \
             (kind SHOWN_ONCE, FIXED_PASSWORD, CONTAINER_LOG, FIRST_VISIT or NONE, variable, \
             service, note: how a person first signs in; never a value; null for a generated \
             entry that nobody read).",
        ),
        (
            "composeFile",
            "string",
            "The text of the Compose file. It holds no secret.",
        ),
    ])
}

async fn show_entry(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: ShowInput = parse(arguments)?;
    let found = show::fetch(hub, &input.id).await?;
    let mut entry = json(&found);
    let compose = entry
        .as_object_mut()
        .and_then(|fields| fields.remove("composeFile"))
        .unwrap_or(Value::Null);
    Ok(Value::Object(object([
        ("entry", entry),
        ("composeFile", compose),
    ])))
}

fn install_definition() -> Definition {
    Definition::new::<InstallInput>(
        "anima_catalogue_install",
        Access::Write,
        Effect::Acts,
        "Asks the hub to install one entry of the catalogue on a device (R-234, task H60). An \
         entry that needs the socket of the container engine is never installed; a shell is \
         installed only by a person in the Anima app in a web browser, never by an agent; a \
         generated entry needs digest, the digest of its image, and from an agent a passed \
         test on a machine with that image; a database waits for task H6; a machine whose \
         processor no build of an image has is NOT_FOR_THIS_PROCESSOR (task H315). A refusal \
         reaches no machine. When no refusal applies, the hub queues the install as a managed apply, \
         which needs an operator session: an API key or an agent gets FORBIDDEN. Set request \
         to true to prepare the tested default install through the scoped Hosting handoff. \
         This requires the existing Hosting request permission and separate browser approval. \
         Follow the returned request ID with anima_hosting_status. It never returns the \
         generated values that the install shows a person one time (task H288).",
    )
    .returns(&[
        (
            "request",
            "object",
            "Only in preparation mode: scoped request ID, exact recipe and target, expiry, state and browser review path.",
        ),
        (
            "needsOpenToNetwork",
            "boolean",
            "The entry needs the setting Open to the network at the machine.",
        ),
    ])
    .returns_nullable("refusal", "string", "NOT_LISTED, ENGINE_SOCKET, SHELL_NEEDS_PERSON, GENERATED_NEEDS_DIGEST, \
             GENERATED_NOT_TESTED, INSTALL_NOT_BUILT or NOT_FOR_THIS_PROCESSOR; null when the hub queued the install.")
    .returns_nullable("apply", "object", "The queued apply (id, applicationId, state); null with a refusal.")
    .returns_nullable("reason", "string", "The fixed text of the refusal; null when the hub queued the install.")
}

async fn install_entry(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: InstallInput = parse(arguments)?;
    if input.request {
        if input.digest.is_some() {
            return Err(ToolError::Refused(
                "An operator-review request supports the tested default install without a digest override."
                    .to_owned(),
            ));
        }
        let request = hosting::prepare(hub, &input.device, input.id, input.recipe_revision).await?;
        return Ok(json!({ "request": request }));
    }
    if input.recipe_revision.is_some() {
        return Err(ToolError::Refused(
            "Use recipeRevision only when requesting operator review.".to_owned(),
        ));
    }
    let answer = install::ask(hub, &input.id, &input.device, input.digest).await?;
    // Never shownOnce: no tool returns a secret (task H288, OD-HOST-127).
    Ok(Value::Object(object([
        ("refusal", json(&answer.refusal)),
        ("reason", json!(answer.reason)),
        ("needsOpenToNetwork", json!(answer.needs_open_to_network)),
        ("apply", json(&answer.apply)),
    ])))
}

fn profiles_definition() -> Definition {
    Definition::new::<ProfilesInput>(
        "anima_catalogue_profiles",
        Access::Read,
        Effect::Reads,
        "The GPU hardware profiles of Anima OS (AOS-051): the firmware and the drivers of one GPU \
         vendor each, from the modules of os/profiles/. For Anima OS only. No machine is reached, \
         and nothing here enables a profile on a device.",
    )
    .returns(&[
        ("count", "integer", "How many profiles are listed."),
        (
            "profiles",
            "array",
            "One profile each: name (amd, intel or nvidia), vendor, pciVendor (0x and four \
             hexadecimal digits), firmware (folders of linux-firmware), graphicsPackages, \
             reviewed (true for each module of os/profiles/) and notice (the fixed text that the \
             profile is for Anima OS only).",
        ),
    ])
}

async fn list_profiles(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let ProfilesInput {} = parse(arguments)?;
    let found = profiles::fetch(hub).await?;
    Ok(Value::Object(object([
        ("count", json!(found.len())),
        ("profiles", json(&found)),
    ])))
}
