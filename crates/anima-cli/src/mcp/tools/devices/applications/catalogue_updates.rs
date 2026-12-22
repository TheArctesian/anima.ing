//! The updates that the catalogue offers the applications installed from it (HOST-065, HOST-066,
//! HOST-068, HOST-057; tasks H317 and H320). Read only. The version notes and the diff of the
//! recipe files hold no secret: the hub keeps the shipped recipe files of an install, never the
//! environment file of the machine, so no value of it can reach a result.

use rmcp::model::JsonObject;
use serde_json::{Value, json};

use super::super::DeviceTool;
use crate::catalogue::updates::{self, Application, DiffArgs, UpdatesArgs};
use crate::hub::Hub;
use crate::mcp::arguments::{json, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;

const APPLICATION: &str = "One object: applicationId, entryId, name, version and revision of the \
    install, installedAt, state (UP_TO_DATE, UPDATE, SKIPPED or LEFT_CATALOGUE), deprecated \
    (note and replacement, or null) and update (null, or the offered version, revision and the \
    notes of each version that it crosses).";

/// The K1 application with no `update.changes`: the diff is a field of its own, which keeps its
/// line breaks (MCP-008, `mcp/untrusted.rs`).
fn without_changes(application: &Application) -> Value {
    let mut value = json(application);
    if let Some(update) = value.get_mut("update").and_then(Value::as_object_mut) {
        update.remove("changes");
    }
    value
}

/// The definition of a tool of catalogue updates.
pub fn definition_of(tool: DeviceTool) -> Definition {
    if matches!(tool, DeviceTool::CatalogueDiff) {
        return Definition::new::<DiffArgs>(
            "anima_catalogue_diff",
            Access::Read,
            Effect::Reads,
            "The update of one application installed from the catalogue: the notes of each \
             version that it crosses, and the unified diff of its recipe files (the Compose file \
             and environment.example), installed against offered. Never the environment file of \
             the machine. It changes nothing. Next: anima_container_update_skip with entry to \
             skip the version.",
        )
        .returns(&[
            ("application", "object", APPLICATION),
            (
                "files",
                "array",
                "The name of each recipe file that the update changes.",
            ),
            (
                "diff",
                "string",
                "The unified diff of each changed file, installed/<file> against \
              offered/<file>, three lines of context; empty when there is no update.",
            ),
        ]);
    }
    Definition::new::<UpdatesArgs>(
        "anima_catalogue_updates",
        Access::Read,
        Effect::Reads,
        "The applications installed on one device from the catalogue, each with its state: \
         UP_TO_DATE, UPDATE (another pinned version or a higher revision), SKIPPED (an update \
         skipped with anima_container_update_skip) or LEFT_CATALOGUE (it keeps running, with no \
         updates). It reads only records of the hub and changes nothing. Next: \
         anima_catalogue_diff.",
    )
    .returns(&[
        ("applications", "array", APPLICATION),
        ("count", "integer", "How many."),
    ])
}

/// Calls a tool of catalogue updates.
///
/// # Errors
/// [`ToolError`] for wrong arguments, an unknown device or application, or the hub's refusal.
pub async fn call(
    tool: DeviceTool,
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    if matches!(tool, DeviceTool::CatalogueDiff) {
        let input: DiffArgs = parse(arguments)?;
        let application = updates::find(hub, &input).await?;
        let changes = (application.update.as_ref()).map_or(&[][..], |update| &update.changes[..]);
        let files: Vec<&str> = changes.iter().map(|change| change.file.as_str()).collect();
        let diff: String = changes.iter().map(|change| change.diff.as_str()).collect();
        let application = without_changes(&application);
        return Ok(json!({ "application": application, "files": files, "diff": diff }));
    }
    let input: UpdatesArgs = parse(arguments)?;
    let found = updates::fetch(hub, &input.device).await?;
    let applications: Vec<Value> = found.iter().map(without_changes).collect();
    Ok(json!({ "applications": applications, "count": found.len() }))
}
