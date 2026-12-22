//! Read Compose apply, removal and adopted project metadata and where an application's file comes
//! from, and bring an application back to its kept images (K10 Section 6.4.12 lets a tool ask).
//! Submitting files, cancelling an apply, removing an application, changing its source and acting
//! on an adopted project belong to the signed-in operator.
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
    /// Request the applied commit for this exact machine UUID.
    device_id: Option<String>,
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
            "Read the saved source and last queued commit. Supply the exact device UUID to read just the applied Git commit and settlement time for the matching saved source. The applied evidence can be unavailable. Changing the source belongs to the signed-in operator.",
        )
        .returns_nullable("appliedSource", "object", "With device_id, only the applied commit and settlement time, or null.")
        .returns_nullable("source", "object", "Without device_id, the stored source metadata or null. commit is the last queued SHA.")
    } else if tool == DeviceTool::ApplicationBack {
        Definition::new::<Application>(
            "anima_application_back",
            Access::Write,
            Effect::Acts,
            "Roll back one verified application installation to the earlier images kept on its machine, with no pull. The Hub checks the same installation at queue and dispatch. Volumes keep their current data, which can be incompatible with the earlier application. Use anima_application_back_status with the returned ID to follow the same request and read its reported health.",
        ).returns(&[("back", "object", "The ID, application ID, device ID, state and reason.")])
    } else if tool == DeviceTool::ApplicationBackStatus {
        Definition::new::<Status>(
            "anima_application_back_status",
            Access::Read,
            Effect::Reads,
            "Read the exact image rollback receipt by ID. The result reports operation state, observed health and the dataNotRestored flag. This is a read. Retry it with the same ID if unavailable.",
        ).returns(&[("back", "object", "The ID, application ID, device ID, state, reason, health and dataNotRestored.")])
    } else if tool == DeviceTool::AdoptedApplyStatus {
        Definition::new::<Removal>(
            "anima_adopted_apply_status",
            Access::Read,
            Effect::Reads,
            "Read the state, reason and health of the exact start, stop, restart or update receipt by request ID. Finishing on Stop confirms the stop. Retry the read with the same ID if it is unavailable.",
        ).returns(&[("request", "object", "The request ID, device ID, project name, action, whether it gets the newest images, state, reason and health.")])
    } else if tool == DeviceTool::ApplicationRemoveStatus {
        Definition::new::<Removal>(
            "anima_application_remove_status",
            Access::Read,
            Effect::Reads,
            "Read a managed application removal by ID, including the requested volume policy and machine-reported counts. A count gives no per-volume or bind-data evidence.",
        ).returns(&[("removal", "object", "The removal ID, application ID, device ID, state, reason, requested removal flags and reported resource counts.")])
    } else if tool == DeviceTool::ApplicationApplies {
        applies_definition()
    } else if tool == DeviceTool::ApplicationApplyStatus {
        Definition::new::<apply::Status>(
            "anima_application_apply_status",
            Access::Read,
            Effect::Reads,
            "Read the state and health of a managed Compose apply. Use checks for bounded tracking. Resume a pending read with the same ID. A failure with reason secret_failed needs a fresh operator submission.",
        ).returns(&[("apply", "object", "The apply ID, application ID, device ID, state, health, reason, queuedAt, the last step, whether the operator can cancel it and what became of a cancel.")])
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
        if let Some(device) = requested.device_id {
            return Ok(
                json!({"appliedSource": source::read_applied(hub, (requested.application_id, device)).await?}),
            );
        }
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
        let requested: apply::Status = parse(arguments)?;
        Ok(json!({ "apply": requested.read(hub).await? }))
    } else {
        let _: Targets = parse(arguments)?;
        Ok(json!({ "devices": apply::list_targets(hub).await? }))
    }
}
