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
use crate::model_copies::policy;
use crate::model_library::documents::{ModelList, ModelShow, model_list, model_show};

mod endpoint;
mod gateway;
mod memory;
mod on_machine;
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
    /// The connected providers of cloud models (MGW-016).
    Gateway,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ListInput {}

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

const VARIANT_KEYS: [&str; 6] = [
    "address",
    "tag",
    "format",
    "quantisation",
    "sourceRepository",
    "sizeBytes",
];

impl ModelTool {
    pub const ALL: [Self; 19] = [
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
        Self::Gateway,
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
            Self::Found | Self::Find | Self::Use => on_machine::definition(self),
            Self::Fit => fit_definition(),
            Self::Search | Self::Featured | Self::SearchSettings => search::definition(self),
            Self::Add => sources::add_definition(),
            Self::Sources => sources::sources_definition(),
            Self::Gateway => gateway::definition(),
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
            Self::Found | Self::Find | Self::Use => on_machine::call(self, hub, arguments).await,
            Self::Fit | Self::Keep | Self::Validate | Self::Combinations => {
                self.call_runtime(hub, arguments).await
            }
            Self::Search | Self::Featured | Self::SearchSettings => {
                search::call(self, hub, arguments).await
            }
            Self::Add => sources::add(hub, arguments).await,
            Self::Sources => sources::sources(hub, arguments).await,
            Self::Gateway => gateway::list(hub, arguments).await,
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
