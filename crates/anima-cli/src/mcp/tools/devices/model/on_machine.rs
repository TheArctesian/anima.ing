//! The models that the machines found in the folders of other tools (PULL-012, R-444).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::ModelTool;
use crate::hub::Hub;
use crate::mcp::arguments::{json, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;
use crate::model_copies::found;

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FoundInput {
    /// Include the state of this job ID returned by `anima_model_find`.
    scan: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct DeviceInput {
    /// The device's ID or its exact name.
    device: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct UseInput {
    /// The device's ID or its exact name.
    device: String,
    /// The found model: its key, or the name that its tool shows.
    model: String,
}

/// The tools of the found models (PULL-012, R-444).
pub(super) fn definition(tool: ModelTool) -> Definition {
    match tool {
        ModelTool::Found => Definition::new::<FoundInput>(
            "anima_model_found",
            Access::Read,
            Effect::Reads,
            "The models that each machine found where Ollama, LM Studio, the Hugging Face \
             cache or a folder of its settings keeps them, from its last model report, with \
             no copy that uses them: the machine, the tool, the name that the tool shows, \
             the format, the size, whether it is usable (GGUF only) and its key. Never a \
             path. Supply scan to include its current state. Next: anima_model_find, anima_model_use.",
        )
        .returns(&[
            ("found", "array", "The latest reports of found models."),
            ("scan", "object", "The state of the requested scan, when supplied."),
        ]),
        ModelTool::Find => Definition::new::<DeviceInput>(
            "anima_model_find",
            Access::Write,
            Effect::Adds,
            "Asks one machine for its model state, so that it reads its found models again. \
             Returns the job ID. Pass it as scan to anima_model_found to review state and results. A machine \
             whose setting findModels is off lists none.",
        )
        .returns(&[("job", "string", "The ID of the job.")]),
        ModelTool::Use => Definition::new::<UseInput>(
            "anima_model_use",
            Access::Write,
            Effect::Adds,
            "Uses a found model of one machine where it is, by its key or the name that its \
             tool shows: the machine reads each file and keeps its size and SHA-256, checks \
             them again at each load, and never writes in the folder of the tool. Only a \
             GGUF model. Returns the copy; follow it with anima_model_copies.",
        )
        .returns(&[("copy", "object", "The copy that the hub asked for.")]),
        _ => unreachable!("only the tools of the found models"),
    }
}

pub(super) async fn call(
    tool: ModelTool,
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    match tool {
        ModelTool::Found => list(hub, arguments).await,
        ModelTool::Find => find(hub, arguments).await,
        ModelTool::Use => adopt(hub, arguments).await,
        _ => unreachable!("only the tools of the found models"),
    }
}

async fn list(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: FoundInput = parse(arguments)?;
    if let Some(id) = input.scan {
        return Ok(json(&found::review(hub, id).await?));
    }
    Ok(json!({ "found": json(&found::fetch(hub).await?) }))
}

async fn find(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: DeviceInput = parse(arguments)?;
    Ok(json!({ "job": found::find(hub, &input.device).await? }))
}

async fn adopt(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: UseInput = parse(arguments)?;
    let copy = found::use_found(hub, &input.device, &input.model).await?;
    Ok(json!({ "copy": json(&copy) }))
}
