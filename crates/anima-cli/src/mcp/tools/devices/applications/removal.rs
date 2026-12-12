//! Read-only removal review. The existing operator action and receipt keep their authority (H88).

use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

use crate::{
    applications::removal,
    hub::Hub,
    mcp::{
        arguments::{json, parse},
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Target {
    /// Exact `managedApplicationId` from `anima_application_list`.
    #[schemars(with = "String")]
    application_id: Uuid,
    /// Exact ID of its observed machine.
    #[schemars(with = "String")]
    device_id: Uuid,
}

pub(in crate::mcp::tools::devices) fn definition() -> Definition {
    Definition::new::<Target>(
        "anima_application_remove_plan",
        Access::Read,
        Effect::Reads,
        "Review one managed application on its exact device. Returns observed containers and image references, \
         associated route IDs, and the data retention defaults. Purge ownership of volumes, bind folders and images is unknown. \
         This read queues no removal. Only the operator submits a removal. Use anima_application_remove_status with an existing receipt.",
    )
    .returns(&[
        ("applicationId", "string", "Exact application."),
        ("deviceId", "string", "Exact device."),
        ("containers", "array", "Observed managed container IDs and image references."),
        ("routeReferences", "array", "Routes that refer to the exact application and device."),
        ("routeRead", "string", "Observed, unavailable, or incomplete due to differing target identity."),
        ("retainDataByDefault", "boolean", "Volumes, bind data and retained copies stay by default."),
        ("retainImagesByDefault", "boolean", "Images stay by default."),
        ("purgeRequiresLocalPermission", "boolean", "The device must allow volume deletion."),
        ("removesApplicationFiles", "boolean", "The application files are removed in the existing operator action."),
        ("volumeOwnership", "string", "Unknown under the ordinary read contract."),
        ("bindFolders", "string", "Unknown under the ordinary read contract."),
        ("imageOwnership", "string", "Unknown under the ordinary read contract."),
    ])
}

pub(in crate::mcp::tools::devices) async fn call(
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    let target: Target = parse(arguments)?;
    let impact = removal::read(hub, (target.application_id, target.device_id)).await?;
    Ok(json(&impact))
}
