//! Read Compose apply, removal and adopted project metadata and where an application's file comes
//! from, and bring an application back to its kept images (K10 Section 6.4.12 lets a tool ask).
//! Submitting files, removing an application, changing its source and acting on an adopted project
//! belong to the signed-in operator.
use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    containers::apply::{
        self, adopted, back,
        progress::{Applies, ApplyRead},
        removal, source,
    },
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::Access,
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

use super::DeviceTool;

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Status {
    /// The apply ID returned to the operator.
    id: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Targets {}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Removal {
    /// The removal or request ID returned to the operator.
    id: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Source {
    /// The application ID.
    application_id: String,
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct Application {
    /// The application ID of a managed application.
    application: String,
}

pub(super) fn definition_of(tool: DeviceTool) -> Definition {
    if tool == DeviceTool::ApplicationSource {
        Definition::new::<Source>(
            "anima_application_source",
            Access::Read,
            Effect::Reads,
            "Read where a managed application's Compose file comes from: the repository ID, the path, the branch, the applied commit, how it follows the branch and a commit that waits or is held. No file text is returned. Changing the source belongs to the signed-in operator.",
        ).returns(&[("source", "object", "The source, or null when the application was not installed from a repository.")])
    } else if tool == DeviceTool::ApplicationBack {
        Definition::new::<Application>(
            "anima_application_back",
            Access::Write,
            Effect::Acts,
            "Queue the way back of a managed application to the images of its kept version, with no pull. It does not bring back data: a volume keeps the data of the newer version. A queued request is not completion. Use anima_application_back_status with the returned ID; it gives the health after the wait.",
        ).returns(&[("back", "object", "The ID, application ID, device ID, state and reason.")])
    } else if tool == DeviceTool::ApplicationBackStatus {
        Definition::new::<Status>(
            "anima_application_back_status",
            Access::Read,
            Effect::Reads,
            "Read the state of a way back of a managed application by its ID, its health after the wait, and whether data was not brought back.",
        ).returns(&[("back", "object", "The ID, application ID, device ID, state, reason, health and dataNotRestored.")])
    } else if tool == DeviceTool::AdoptedApplyStatus {
        Definition::new::<Removal>(
            "anima_adopted_apply_status",
            Access::Read,
            Effect::Reads,
            "Read the state, reason and health of a start, stop, restart or update of a Compose project adopted at the machine, by its request ID.",
        ).returns(&[("request", "object", "The request ID, device ID, project name, action, whether it gets the newest images, state, reason and health.")])
    } else if tool == DeviceTool::ApplicationRemoveStatus {
        Definition::new::<Removal>(
            "anima_application_remove_status",
            Access::Read,
            Effect::Reads,
            "Read the state of a removal of a managed application by its ID, and the count of containers, networks, volumes and images that it took away.",
        ).returns(&[("removal", "object", "The removal ID, application ID, device ID, state, reason, what was asked and what was removed.")])
    } else if tool == DeviceTool::ApplicationApplies {
        applies_definition()
    } else if tool == DeviceTool::ApplicationApplyStatus {
        Definition::new::<Status>(
            "anima_application_apply_status",
            Access::Read,
            Effect::Reads,
            "Read the state and health of a managed Compose apply by its ID. A failed attempt with reason secret_failed needs a fresh operator submission.",
        ).returns(&[("apply", "object", "The apply ID, application ID, device ID, state, health and reason.")])
    } else {
        Definition::new::<Targets>(
            "anima_application_apply_targets",
            Access::Read,
            Effect::Reads,
            "List devices that recently advertised a paired Compose applications service.",
        )
        .returns(&[("devices", "array", "One ID and name per device.")])
    }
}

fn applies_definition() -> Definition {
    Definition::new::<Applies>(
        "anima_application_applies",
        Access::Read,
        Effect::Reads,
        "List recent managed Compose applies on one device. With recover: true, find your older operations to follow by ID. Recovery checks the current credential and returns scoped metadata, with no log or files.",
    ).returns(&[
        ("applies", "array", "The device's recent applies in the default mode."),
        ("rows", "array", "Recovery rows with operation ID and scoped request ID when available."),
        ("nextCursor", "string", "Present when another recovery page is available. Use it as after with the same filters."),
    ])
}

pub(super) async fn call(
    tool: DeviceTool,
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    if tool == DeviceTool::ApplicationSource {
        let requested: Source = parse(arguments)?;
        Ok(json!({ "source": source::read(hub, requested.application_id).await? }))
    } else if tool == DeviceTool::ApplicationBack {
        let requested: Application = parse(arguments)?;
        Ok(json!({ "back": back::queue(hub, requested.application).await? }))
    } else if tool == DeviceTool::ApplicationBackStatus {
        let requested: Status = parse(arguments)?;
        Ok(json!({ "back": back::status(hub, requested.id).await? }))
    } else if tool == DeviceTool::AdoptedApplyStatus {
        let requested: Removal = parse(arguments)?;
        Ok(json!({ "request": adopted::status(hub, requested.id).await? }))
    } else {
        call_apply(tool, hub, arguments).await
    }
}

/// The tools that read applies and removals, and the devices that take an apply.
async fn call_apply(
    tool: DeviceTool,
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    if tool == DeviceTool::ApplicationRemoveStatus {
        let requested: Removal = parse(arguments)?;
        Ok(json!({ "removal": removal::status(hub, requested.id).await? }))
    } else if tool == DeviceTool::ApplicationApplies {
        let requested: Applies = parse(arguments)?;
        match requested.read(hub).await? {
            ApplyRead::Device(applies) => Ok(json!({ "applies": applies })),
            ApplyRead::Recovery(page) => Ok(crate::mcp::arguments::json(&page)),
        }
    } else if tool == DeviceTool::ApplicationApplyStatus {
        let requested: Status = parse(arguments)?;
        Ok(json!({ "apply": apply::status(hub, requested.id).await? }))
    } else {
        let _: Targets = parse(arguments)?;
        Ok(json!({ "devices": apply::list_targets(hub).await? }))
    }
}
