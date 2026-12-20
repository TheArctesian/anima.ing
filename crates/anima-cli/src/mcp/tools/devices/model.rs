//! SEL-005, PULL-001, PULL-007, PULL-009, PULL-011, PULL-012, FIT-005, RTC-007, CMD-030; the server cleans and
//! caps each string from Hugging Face (MCP-008). A pull and a removal are open to an API key; the hub records the
//! actor (R-326).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::devices::get::resolve;
use crate::hub::Hub;
use crate::mcp::arguments::{json, object, parse, short};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;
use crate::model_copies::copies::fetch;
use crate::model_copies::documents::{ModelPull, model_pull};
use crate::model_copies::{found, policy};
use crate::model_library::documents::{ModelList, ModelShow, model_list, model_show};

mod endpoint;
mod memory;
mod removal;
mod search;
mod sources;
mod validation;

use memory::{fit, fit_definition, keep, keep_definition};
use removal::{remove, remove_definition};
use validation::{combinations, combinations_definition, validate, validate_definition};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModelTool {
    List,
    Show,
    Endpoint,
    Copies,
    Pull,
    Remove,
    Found,
    Find,
    Use,
    Fit,
    Keep,
    Validate,
    Combinations,
    Search,
    Featured,
    SearchSettings,
    Add,
    Sources,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListInput {}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct FoundInput {
    /// Include the state of this job ID returned by `anima_model_find`.
    scan: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CopiesInput {
    /// Read the last observed load and its timestamp for each exact copy.
    #[serde(default)]
    memory_policy: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ShowInput {
    /// The model's name, an alias, or name:tag.
    name: String,
    /// Add the file list of each variant with its SHA-256 values.
    #[serde(default)]
    detail: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CopyInput {
    /// The device's ID or its exact name.
    device: String,
    /// The variant, name:tag, such as qwen3:8b-q4_k_m.
    model: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DeviceInput {
    /// The device's ID or its exact name.
    device: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct UseInput {
    /// The device's ID or its exact name.
    device: String,
    /// The found model: its key, or the name that its tool shows.
    model: String,
}

const VARIANT_KEYS: [&str; 6] = [
    "address",
    "tag",
    "format",
    "quantisation",
    "sourceRepository",
    "sizeBytes",
];

impl ModelTool {
    pub const ALL: [Self; 18] = [
        Self::List,
        Self::Show,
        Self::Endpoint,
        Self::Copies,
        Self::Pull,
        Self::Remove,
        Self::Found,
        Self::Find,
        Self::Use,
        Self::Fit,
        Self::Keep,
        Self::Validate,
        Self::Combinations,
        Self::Search,
        Self::Featured,
        Self::SearchSettings,
        Self::Add,
        Self::Sources,
    ];

    #[must_use]
    pub fn definition(self) -> Definition {
        match self {
            Self::List => Definition::new::<ListInput>(
                "anima_model_list",
                Access::Read,
                Effect::Reads,
                "The models of the library in name order: name, family, parameter count, \
                 context length, capability tags, licence, publisher, source repositories and \
                 aliases. Each variant has an address name:tag, format, quantisation, repository \
                 and size. Pass the concrete address for a pull. Use anima_model_show with \
                 detail to read each file's size and hash.",
            )
            .returns(&[("models", "array", "The models of the library.")]),
            Self::Show => Definition::new::<ShowInput>(
                "anima_model_show",
                Access::Read,
                Effect::Reads,
                "One model by its name, alias or name:tag: its facts (layers, hidden size, \
                 heads), its publisher and source repositories, and its variants; with \
                 detail, each file with its size and SHA-256 value. Null when there is no \
                 such model.",
            )
            .returns_nullable("model", "object", "The model; null when unknown."),
            Self::Endpoint => endpoint::definition(),
            Self::Copies => Definition::new::<CopiesInput>(
                "anima_model_copies",
                Access::Read,
                Effect::Reads,
                "Each copy of a model that a machine has, pulls or removes: its machine, its \
                 address name:tag, its size, its state (QUEUED, DOWNLOADING, DOWNLOADED, \
                 VALIDATING, VALIDATED, FAILED, REMOVING), the progress of a running pull and \
                 the reason of a failure. Use memoryPolicy for the last observed load, its report time, \
                 and unknown persisted policy. Next: anima_model_pull, anima_model_remove.",
            )
            .returns(&[("copies", "array", "The copies, or their load observations if memoryPolicy was requested.")]),
            Self::Pull => Definition::new::<CopyInput>(
                "anima_model_pull",
                Access::Write,
                Effect::Adds,
                "Asks one machine to download a variant name:tag of the library from its source \
                 and verify each file. A name with no tag is refused with the tags of the model. \
                 A machine that has the variant, or pulls or removes it, refuses a second pull. \
                 Returns the copy; follow it with anima_model_copies.",
            )
            .returns(&[("copy", "object", "The copy that the hub asked for.")]),
            Self::Remove => remove_definition(),
            Self::Keep => keep_definition(),
            Self::Validate => validate_definition(),
            Self::Combinations => combinations_definition(),
            Self::Found | Self::Find | Self::Use => self.found_definition(),
            Self::Fit => fit_definition(),
            Self::Search | Self::Featured | Self::SearchSettings => search::definition(self),
            Self::Add => sources::add_definition(),
            Self::Sources => sources::sources_definition(),
        }
    }

    /// The tools of the found models (PULL-012, R-444).
    fn found_definition(self) -> Definition {
        match self {
            Self::Found => Definition::new::<FoundInput>(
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
            Self::Find => Definition::new::<DeviceInput>(
                "anima_model_find",
                Access::Write,
                Effect::Adds,
                "Asks one machine for its model state, so that it reads its found models again. \
                 Returns the job ID. Pass it as scan to anima_model_found to review state and results. A machine \
                 whose setting findModels is off lists none.",
            )
            .returns(&[("job", "string", "The ID of the job.")]),
            Self::Use => Definition::new::<UseInput>(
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

    /// Runs the tool.
    ///
    /// # Errors
    /// [`ToolError`] for wrong arguments or the hub's refusal.
    pub async fn call(self, hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
        match self {
            Self::List => list(hub, arguments).await,
            Self::Show => show(hub, arguments).await,
            Self::Copies => copies(hub, arguments).await,
            Self::Endpoint => endpoint::call(hub, arguments).await,
            Self::Pull => pull(hub, arguments).await,
            Self::Remove => remove(hub, arguments).await,
            Self::Found => found(hub, arguments).await,
            Self::Find => find(hub, arguments).await,
            Self::Use => use_found(hub, arguments).await,
            Self::Fit | Self::Keep | Self::Validate | Self::Combinations => {
                self.call_runtime(hub, arguments).await
            }
            Self::Search | Self::Featured | Self::SearchSettings => {
                search::call(self, hub, arguments).await
            }
            Self::Add => sources::add(hub, arguments).await,
            Self::Sources => sources::sources(hub, arguments).await,
        }
    }

    async fn call_runtime(
        self,
        hub: &Hub,
        arguments: Option<JsonObject>,
    ) -> Result<Value, ToolError> {
        match self {
            Self::Fit => fit(hub, arguments).await,
            Self::Keep => keep(hub, arguments).await,
            Self::Validate => validate(hub, arguments).await,
            Self::Combinations => combinations(hub, arguments).await,
            _ => unreachable!("only the model runtime and fit tools"),
        }
    }
}

async fn list(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let _: ListInput = parse(arguments)?;
    let models = hub
        .run::<ModelList>(model_list::Variables)
        .await?
        .library_models;
    Ok(Value::Object(object([("models", json(&models))])))
}

async fn show(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: ShowInput = parse(arguments)?;
    let answer = hub
        .run::<ModelShow>(model_show::Variables { name: input.name })
        .await?;
    let mut model = json(&answer.library_model);
    if let Some(variants) = model.get_mut("variants").and_then(Value::as_array_mut) {
        for variant in variants.iter_mut() {
            *variant = short(variant.take(), &VARIANT_KEYS, input.detail);
        }
    }
    Ok(json!({ "model": model }))
}

async fn copies(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: CopiesInput = parse(arguments)?;
    if input.memory_policy {
        return Ok(json!({ "copies": json(&policy::memories(hub).await?) }));
    }
    Ok(json!({ "copies": json(&fetch(hub).await?) }))
}

async fn pull(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: CopyInput = parse(arguments)?;
    let device_id = resolve(hub, &input.device).await?;
    let copy = hub
        .run::<ModelPull>(model_pull::Variables {
            device_id,
            model: input.model,
        })
        .await?
        .pull_model;
    Ok(json!({ "copy": json(&copy) }))
}

async fn found(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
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

async fn use_found(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: UseInput = parse(arguments)?;
    let copy = found::use_found(hub, &input.device, &input.model).await?;
    Ok(json!({ "copy": json(&copy) }))
}
