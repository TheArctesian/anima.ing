//! Remove the exact copy whose machine and variant the operator confirmed (H97, PULL-009).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::devices::get::resolve;
use crate::hub::Hub;
use crate::mcp::arguments::{json, parse};
use crate::mcp::catalogue::Access;
use crate::mcp::definition::{Definition, Effect};
use crate::mcp::outcome::ToolError;
use crate::model_copies::copies::fetch;
use crate::model_copies::documents::{ModelCopyRemove, model_copy_remove};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RemoveInput {
    /// The device's ID or its exact name.
    device: String,
    /// The copy's concrete variant address, name:tag.
    model: String,
    /// The copy ID from `anima_model_copies`, after the operator confirms the removal.
    confirm: String,
}

pub(super) fn remove_definition() -> Definition {
    Definition::new::<RemoveInput>(
        "anima_model_remove",
        Access::Write,
        Effect::Removes,
        concat!(
            "Removes one copy of a variant name:tag from one machine. Read anima_model_copies ",
            "for the copy ID and ask the operator to confirm that copy. Pass the confirmed ID ",
            "in confirm. The machine cancels an active pull or removes the copy's files. Returns ",
            "the copy in REMOVING or null when gone. The library entry and other machines' ",
            "copies remain available.",
        ),
    )
    .returns_nullable("copy", "object", "The copy left; null when it is gone.")
}

pub(super) async fn remove(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: RemoveInput = parse(arguments)?;
    let device_id = resolve(hub, &input.device).await?;
    let found = fetch(hub)
        .await?
        .into_iter()
        .find(|copy| copy.place.id == device_id && copy.address == input.model);
    let Some(copy) = found else {
        return Ok(json!({ "copy": null }));
    };
    if copy.id != input.confirm {
        return Err(ToolError::Refused(
            "Confirm the exact copy ID from anima_model_copies for this machine and variant."
                .to_owned(),
        ));
    }
    let left = hub
        .run::<ModelCopyRemove>(model_copy_remove::Variables { id: copy.id })
        .await?
        .remove_model_copy;
    Ok(json!({ "copy": json(&left) }))
}
