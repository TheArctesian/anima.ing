use rmcp::model::JsonObject;
use schemars::JsonSchema;
use serde::Deserialize;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::{
    catalogue::{
        overrides::api::{self, Change},
        plan,
    },
    hub::Hub,
    mcp::{
        arguments::parse,
        catalogue::{Access, KeyPermission},
        definition::{Definition, Effect},
        outcome::ToolError,
    },
};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ApplyInput {
    /// Exact entry ID returned by the plan.
    entry: String,
    /// Exact machine UUID returned by the plan.
    device: String,
    /// The exact shipped recipe revision returned by the plan.
    recipe_revision: String,
    /// One to sixteen typed settings used in that plan.
    #[schemars(length(min = 1, max = 16))]
    overrides: Vec<Change>,
    /// Exact plan digest returned by `anima_catalogue_plan`.
    plan_digest: String,
    /// Random UUID v4. Retry an ambiguous response with the same UUID and input.
    idempotency_key: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct StatusInput {
    /// Exact request ID returned by `anima_catalogue_apply`.
    id: String,
}

pub(super) fn apply_definition() -> Definition {
    Definition::new::<ApplyInput>(
        "anima_catalogue_apply",
        Access::Permitted(KeyPermission::CatalogueOverrideRequest),
        Effect::Sets,
        "Prepare an exact typed Catalogue override for separate browser review. Give the returned reviewPath to the operator. Preparation queues no probe or install. Browser admission and approval are separate.",
    )
    .returns(&[("request", "object", "Exact entry, target, reviewed plan, request ID, expiry and review path.")])
}

pub(super) fn status_definition() -> Definition {
    Definition::new::<StatusInput>(
        "anima_catalogue_override_status",
        Access::PermittedRead(KeyPermission::CatalogueOverrideRequest),
        Effect::Reads,
        "Follow this credential's exact Catalogue override request by ID. Admission, review, queue and runtime health are separate states.",
    )
    .returns(&[("request", "object", "Scoped request, machine admission state, apply job ID, result and health.")])
}

pub(super) async fn prepare(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: ApplyInput = parse(arguments)?;
    let idempotency = Uuid::parse_str(&input.idempotency_key)
        .ok()
        .filter(|id| id.get_version() == Some(uuid::Version::Random))
        .ok_or_else(|| ToolError::Refused("Give a random UUID v4 idempotency key.".to_owned()))?;
    if Uuid::parse_str(&input.device).is_err() {
        return Err(ToolError::Refused(
            "Give the exact device UUID returned by the plan.".to_owned(),
        ));
    }
    let proposal = api::proposal(
        hub,
        (&input.entry, Some(input.recipe_revision)),
        &input.device,
        input.overrides,
    )
    .await?;
    Ok(json!({"request": api::prepare(hub, &proposal, &input.plan_digest, idempotency).await?}))
}

pub(super) async fn status(hub: &Hub, arguments: Option<JsonObject>) -> Result<Value, ToolError> {
    let input: StatusInput = parse(arguments)?;
    let id = Uuid::parse_str(&input.id)
        .map_err(|_| ToolError::Refused("Give the exact override request UUID.".to_owned()))?;
    Ok(json!({"request": api::status(hub, id).await?}))
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PlanInput {
    /// The exact Catalogue entry ID.
    entry: String,
    /// The exact machine ID or name.
    device: String,
    /// Additional device UUIDs for a default recipe comparison. All IDs must be distinct UUIDs.
    #[schemars(length(min = 1, max = 7))]
    also: Option<Vec<String>>,
    /// Exact recipe revision for a typed override plan. Omit to read the current revision.
    recipe_revision: Option<String>,
    /// Reviewed override values. Omitting them keeps the existing advisory plan.
    #[schemars(length(min = 1, max = 16))]
    overrides: Option<Vec<api::Change>>,
}

pub(super) fn plan_definition() -> Definition {
    Definition::new::<PlanInput>(
        "anima_catalogue_plan",
        Access::Read,
        Effect::Reads,
        "Read an advisory plan for one exact Catalogue recipe and machine. Use also with up to seven more exact machine UUIDs to compare port fit without overrides. Shows shipped recipe facts, the recent Compose advertisement, the Compose file that an install takes and why (a GPU form or compose.yaml), platformFit (FITS, NOT_FOR_THIS_PROCESSOR with the services whose image has no build for the processor of the machine, or UNKNOWN; the install refuses NOT_FOR_THIS_PROCESSOR) and matching ports reported by Docker. Each read can be refused or unknown. With typed overrides, an opted-in requester gets the exact Hub plan without contacting the machine. Install requires a separate request. For an SSH code, an UNAVAILABLE or CONFLICT Docker read, or no recent Compose advertisement of a machine, anima_hosting_setup_request for that machine gives the owner and the place to act, or the limit of Hosting on that machine.",
    )
    .returns(&[("plan", "object", "Recipe revision, image digests, requirements and dated observations. With also, machines contains the port fit, the platform fit and evidence for each requested UUID in order.")])
}

pub(super) async fn read_plan(
    hub: &Hub,
    arguments: Option<JsonObject>,
) -> Result<Value, ToolError> {
    let input: PlanInput = parse(arguments)?;
    if let Some(also) = input.also {
        let ids = plan::comparison::ids(
            &input.device,
            &also,
            input.recipe_revision.is_some() || input.overrides.is_some(),
        )?;
        return Ok(json!({"plan": plan::comparison::read(hub, &input.entry, ids).await?}));
    }
    if let Some(changes) = input.overrides {
        let proposal = api::proposal(
            hub,
            (&input.entry, input.recipe_revision),
            &input.device,
            changes,
        )
        .await?;
        return Ok(json!({"plan": api::preview(hub, &proposal).await?}));
    }
    if input.recipe_revision.is_some() {
        return Err(ToolError::Refused(
            "A recipe revision belongs to a typed override proposal.".to_owned(),
        ));
    }
    Ok(json!({ "plan": plan::read(hub, &input.entry, &input.device).await? }))
}
