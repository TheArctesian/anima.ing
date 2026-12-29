//! The skip of one update (HOST-056, task H319). The change tools change only a record of the
//! hub, so MCP-006 does not apply and they need no confirmation (UI-033 tier none).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    containers::skips::{self, TargetArgs},
    hub::Hub,
    mcp::{
        arguments::{json, parse},
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Target {
    /// The device's ID or exact name.
    device: String,
    /// The image as `anima_container_updates` gives it, or with `entry` the ID of a catalogue entry.
    subject: String,
    /// True when `subject` is a catalogue entry: skip its pinned version.
    #[serde(default)]
    entry: bool,
}

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Skip {
    /// The device's ID or exact name.
    device: String,
    /// The image as `anima_container_updates` gives it, or with `entry` the ID of a catalogue entry.
    subject: String,
    /// True when `subject` is a catalogue entry: skip its pinned version.
    #[serde(default)]
    entry: bool,
    /// The digest (`registryDigest` of `anima_container_updates`) or with `entry` the version to
    /// skip. Default: the newer digest now, or the version that the catalogue pins now.
    #[serde(default)]
    skipped: Option<String>,
}

#[derive(Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Device {
    /// The device's ID or exact name.
    device: String,
}

const SKIP: &str = "One object: deviceId, kind (IMAGE_DIGEST or ENTRY_VERSION), subject (the \
                    image as the hub names it, such as docker.io/library/nginx:latest, or the \
                    entry), skipped (the digest or the version) and skippedAt.";

pub(super) fn skip_definition() -> Definition {
    Definition::new::<Skip>(
        "anima_container_update_skip",
        Access::Write,
        Effect::Sets,
        "Skip one update on a device: the newer image of a tag that anima_container_updates \
         gives as NEWER_IMAGE, or with entry the pinned version of a catalogue entry. From then \
         on anima_container_updates gives it as SKIPPED and counts it in no list of updates, \
         until the registry gives a different digest or the catalogue pins a different version. \
         It changes only a record of the hub, nothing on the device. Undo: \
         anima_container_update_unskip.",
    )
    .returns(&[("skip", "object", SKIP)])
}

pub(super) fn unskip_definition() -> Definition {
    Definition::new::<Target>(
        "anima_container_update_unskip",
        Access::Write,
        Effect::Sets,
        "Take back the skip of one update, so that anima_container_updates gives it as \
         NEWER_IMAGE again. It changes only a record of the hub. Next: \
         anima_container_update_skips.",
    )
    .returns(&[(
        "unskipped",
        "boolean",
        "True when a skip was taken back, false when there was none.",
    )])
}

pub(super) fn list_definition() -> Definition {
    Definition::new::<Device>(
        "anima_container_update_skips",
        Access::Read,
        Effect::Reads,
        "The updates skipped on one device, each until a different digest or version is found. \
         It reads only records of the hub. Next: anima_container_update_unskip.",
    )
    .returns(&[("skips", "array", SKIP), ("count", "integer", "How many.")])
}

fn args(target: Target) -> TargetArgs {
    TargetArgs::new(target.device, target.subject, target.entry)
}

pub(super) async fn skip(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Skip = parse(arguments)?;
    let target = TargetArgs::new(input.device, input.subject, input.entry);
    let made = skips::skip(hub, &target, input.skipped).await?;
    Ok(json!({ "skip": json(&made) }))
}

pub(super) async fn unskip(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Target = parse(arguments)?;
    let removed = skips::unskip(hub, &args(input)).await?;
    Ok(json!({ "unskipped": removed }))
}

pub(super) async fn list(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: Device = parse(arguments)?;
    let found = skips::skipped(hub, &input.device).await?;
    Ok(json!({ "skips": json(&found), "count": found.len() }))
}
