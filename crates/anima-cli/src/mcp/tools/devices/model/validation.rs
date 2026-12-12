//! The MCP tools of the validation of a copy (PULL-011, CMP-006, task L1-8) and of the list of the combinations of a
//! variant, a runtime and a machine (RTC-007). A validation is open to an API key; the hub records the actor (R-326).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::hub::Hub;
use crate::mcp::arguments::{json, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;
use crate::model_copies::combinations;
use crate::model_copies::documents::{ModelCopyValidate, model_copy_validate};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct ValidateInput {
    /// The ID of the copy, as `anima_model_copies` gives it.
    copy: String,
}

/// The tool of the validation of a copy (PULL-011, CMP-006).
pub(super) fn validate_definition() -> Definition {
    Definition::new::<ValidateInput>(
        "anima_model_validate",
        Access::Write,
        Effect::Acts,
        "Validates one copy on the server of its machine that holds it ready: the machine \
         sends a fixed request and the hub records whether the answer was correct. Only a \
         DOWNLOADED or VALIDATED copy that is loaded; load it first. Returns the copy, \
         VALIDATING; follow its runtime result with anima_model_combinations.",
    )
    .returns(&[("copy", "object", "The copy, VALIDATING.")])
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CombinationsInput {
    /// Include the Hub's failure or staleness reason for the exact copy when available.
    #[serde(default)]
    detail: bool,
}

/// The tool of the list of the combinations (RTC-007).
pub(super) fn combinations_definition() -> Definition {
    Definition::new::<CombinationsInput>(
        "anima_model_combinations",
        Access::Read,
        Effect::Reads,
        "Each combination of a variant, a runtime and a machine that a validation was asked \
         for: the machine, the variant name:tag, the runtime, its version and backend, the \
         state (VALIDATING, VALIDATED, or DOWNLOADED after a failure or a change of the \
         runtime) and when it was validated. Set detail for the current failure or staleness reason. Next: anima_model_validate.",
    )
    .returns(&[("combinations", "array", "The combinations.")])
}

pub(super) async fn validate(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: ValidateInput = parse(arguments)?;
    let copy = hub
        .run::<ModelCopyValidate>(model_copy_validate::Variables { id: input.copy })
        .await?
        .validate_model_copy;
    Ok(json!({ "copy": json(&copy) }))
}

pub(super) async fn combinations(
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    let input: CombinationsInput = parse(arguments)?;
    let listed = if input.detail {
        json(&combinations::describe(hub).await?)
    } else {
        json(&combinations::fetch(hub).await?)
    };
    Ok(json!({ "combinations": listed }))
}
