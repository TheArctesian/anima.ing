//! Model import and source policy reads through the existing authorizations (H95).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use super::ListInput;
use crate::{
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
    model_library::{add as library, source},
};

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct AddInput {
    /// Exact public Hugging Face repository in organisation/name form.
    repository: String,
    /// Library model name. The Hub uses the repository name by default.
    name: Option<String>,
}

pub(super) fn add_definition() -> Definition {
    Definition::new::<AddInput>(
        "anima_model_add",
        Access::Write,
        Effect::Acts,
        "Import one public Hugging Face repository of an approved organisation into the library.          Existing variants of the same model and tag are replaced. The Hub fetches repository          metadata and may read bounded files to pin their hashes. The action queues no machine          download. A separate signed-in operator reviews unapproved repositories in Hosting.",
    )
    .returns(&[("model", "object", "The resulting library model and variant addresses.")])
}

pub(super) fn sources_definition() -> Definition {
    Definition::new::<ListInput>(
        "anima_model_sources",
        Access::Read,
        Effect::Reads,
        "Read the Hub's approved organisations and its current base-publisher approval mode.          Changes to trust are made by a person. Community search is a separate setting in          anima_model_search_settings.",
    )
    .returns(&[
        ("approvedSources", "array", "Approved Hugging Face organisations."),
        ("publisherApproval", "string", "The Hub's current approval mode."),
    ])
}

pub(super) async fn add(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: AddInput = parse(arguments)?;
    let added = library::repository(hub, input.repository, input.name, false).await?;
    Ok(json!({ "model": added }))
}

pub(super) async fn sources(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let _: ListInput = parse(arguments)?;
    let (approved, mode) = tokio::try_join!(source::approved(hub), source::publisher_mode(hub))?;
    Ok(json!({ "approvedSources": approved, "publisherApproval": mode }))
}
