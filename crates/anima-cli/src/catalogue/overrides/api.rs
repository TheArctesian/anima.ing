mod types;
pub(crate) use types::{Change, Effective, Plan, Proposal, Request, Value};

use graphql_client::GraphQLQuery;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{devices::get::resolve, failure::Failure, hub::Hub};

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/catalogue/overrides/operations.graphql"
)]
struct CatalogueOverrideRevision;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/catalogue/overrides/operations.graphql",
    variable_types("super::Proposal")
)]
struct CatalogueOverridePreview;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/catalogue/overrides/operations.graphql",
    variable_types("super::Preparation")
)]
struct CatalogueOverridePrepare;

#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "schema.graphql",
    query_path = "src/catalogue/overrides/operations.graphql"
)]
struct CatalogueOverrideReceipt;

// Keep the shared CLI/MCP JSON projection and its strict UUID and integer decoding.
type DateTime = String;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Preparation {
    proposal: Proposal,
    plan_digest: String,
    idempotency_key: Uuid,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlanResponse {
    catalogue_override_plan: Plan,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreparedResponse {
    prepare_catalogue_override: Request,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RequestResponse {
    catalogue_override_request: Option<Request>,
}

pub(crate) async fn proposal(
    hub: &Hub,
    (entry, revision): (&str, Option<String>),
    device: &str,
    changes: Vec<Change>,
) -> Result<Proposal, Failure> {
    validate(&changes)?;
    let device_id = Uuid::parse_str(&resolve(hub, device).await?).map_err(|_| invalid_receipt())?;
    let recipe_revision = if let Some(revision) = revision {
        revision
    } else {
        let response = hub
            .run::<CatalogueOverrideRevision>(catalogue_override_revision::Variables {
                id: entry.to_owned(),
            })
            .await?;
        response
            .catalogue_entry
            .filter(|recipe| recipe.id == entry)
            .ok_or_else(|| Failure::NotFound {
                message: "That exact Catalogue entry is unavailable.".to_owned(),
                hint: None,
            })?
            .hosting_revision
    };
    if !digest(&recipe_revision) {
        return Err(usage(
            "The recipe revision must be a lowercase SHA-256 digest.",
        ));
    }
    Ok(Proposal {
        entry_id: entry.to_owned(),
        recipe_revision,
        device_id,
        changes,
    })
}

pub(crate) async fn preview(hub: &Hub, proposal: &Proposal) -> Result<Plan, Failure> {
    let response: PlanResponse = hub
        .send(&CatalogueOverridePreview::build_query(
            catalogue_override_preview::Variables {
                input: proposal.clone(),
            },
        ))
        .await?;
    let plan = response.catalogue_override_plan;
    if !plan_matches(&plan, proposal) {
        return Err(invalid_receipt());
    }
    Ok(plan)
}

pub(crate) async fn prepare(
    hub: &Hub,
    proposal: &Proposal,
    plan: &str,
    idempotency_key: Uuid,
) -> Result<Request, Failure> {
    if !digest(plan) || idempotency_key.get_version() != Some(uuid::Version::Random) {
        return Err(usage(
            "Use the exact plan digest and a random UUID idempotency key.",
        ));
    }
    let response: PreparedResponse = hub
        .send(&CatalogueOverridePrepare::build_query(
            catalogue_override_prepare::Variables {
                input: Preparation {
                    proposal: proposal.clone(),
                    plan_digest: plan.to_owned(),
                    idempotency_key,
                },
            },
        ))
        .await?;
    let request = response.prepare_catalogue_override;
    if !valid(&request) || !plan_matches(&request.plan, proposal) || request.plan.digest != plan {
        return Err(invalid_receipt());
    }
    Ok(request)
}

pub(crate) async fn status(hub: &Hub, id: Uuid) -> Result<Request, Failure> {
    let response: RequestResponse = hub
        .send(&CatalogueOverrideReceipt::build_query(
            catalogue_override_receipt::Variables { id: id.to_string() },
        ))
        .await?;
    let request = response
        .catalogue_override_request
        .ok_or_else(|| Failure::NotFound {
            message: "That Catalogue override request is unavailable to this credential."
                .to_owned(),
            hint: None,
        })?;
    if request.id != id || !valid(&request) {
        return Err(invalid_receipt());
    }
    Ok(request)
}

fn valid(request: &Request) -> bool {
    !request.id.is_nil()
        && !request.application_id.is_nil()
        && request.revision > 0
        && digest(&request.plan.digest)
        && request.review_path == format!("/hosting/catalogue/overrides/{}", request.id)
        && request.job_id.is_some() == (request.state == "QUEUED")
}

fn plan_matches(plan: &Plan, proposal: &Proposal) -> bool {
    plan.entry_id == proposal.entry_id
        && plan.recipe_revision == proposal.recipe_revision
        && plan.device_id == proposal.device_id
        && digest(&plan.digest)
        && proposal.changes.iter().all(|change| {
            plan.effective.iter().any(|setting| {
                setting.slot == change.slot && matches_change(&setting.effective, &change.value)
            })
        })
}

fn matches_change(effective: &Effective, requested: &Value) -> bool {
    match (effective, requested) {
        (Effective::Port { published_port, .. }, Value::PublishedPort(port)) => {
            published_port == port
        }
        (Effective::Boolean { enabled }, Value::EnvironmentBoolean(signal)) => enabled == signal,
        (Effective::Integer { number }, Value::EnvironmentInteger(amount)) => number == amount,
        (Effective::Choice { choice }, Value::EnvironmentChoice(id)) => choice == id,
        _ => false,
    }
}

pub(super) fn validate(changes: &[Change]) -> Result<(), Failure> {
    let mut slots = std::collections::BTreeSet::new();
    if !(1..=16).contains(&changes.len())
        || !changes.iter().all(|change| {
            let closed_choice = match &change.value {
                Value::EnvironmentChoice(choice) => name(choice),
                _ => true,
            };
            name(&change.slot) && slots.insert(&change.slot) && closed_choice
        })
    {
        return Err(usage(
            "Use one to sixteen distinct, reviewed typed override slots.",
        ));
    }
    Ok(())
}

fn name(candidate: &str) -> bool {
    let valid = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    candidate.len() <= 63
        && candidate.bytes().next().is_some_and(valid)
        && candidate
            .bytes()
            .all(|byte| valid(byte) || b"-_".contains(&byte))
}

pub(super) fn digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub(super) fn usage(message: &str) -> Failure {
    Failure::Usage {
        message: message.to_owned(),
        hint: None,
    }
}

fn invalid_receipt() -> Failure {
    Failure::Conflict {
        message: "The Hub returned a different Catalogue override binding.".to_owned(),
    }
}
