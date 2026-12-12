mod types;
pub(crate) use types::{Change, Effective, Plan, Proposal, Request, Value};

use graphql_client::QueryBody;
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::json;
use uuid::Uuid;

use crate::{devices::get::resolve, failure::Failure, hub::Hub};

const REVISION: &str = include_str!("revision.graphql");
const PREVIEW: &str = concat!(
    include_str!("preview.graphql"),
    include_str!("plan-fields.graphql")
);
const PREPARE: &str = concat!(
    include_str!("prepare.graphql"),
    include_str!("request-fields.graphql"),
    include_str!("plan-fields.graphql")
);
const STATUS: &str = concat!(
    include_str!("status.graphql"),
    include_str!("request-fields.graphql"),
    include_str!("plan-fields.graphql")
);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RevisionResponse {
    catalogue_entry: Option<EntryRevision>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EntryRevision {
    id: String,
    hosting_revision: String,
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
    entry: &str,
    device: &str,
    revision: Option<String>,
    changes: Vec<Change>,
) -> Result<Proposal, Failure> {
    validate(&changes)?;
    let device_id = Uuid::parse_str(&resolve(hub, device).await?).map_err(|_| invalid_receipt())?;
    let recipe_revision = match revision {
        Some(revision) => revision,
        None => {
            let response: RevisionResponse = send(
                hub,
                ("CatalogueOverrideRevision", REVISION),
                json!({ "id": entry }),
            )
            .await?;
            response
                .catalogue_entry
                .filter(|recipe| recipe.id == entry)
                .ok_or_else(|| Failure::NotFound {
                    message: "That exact Catalogue entry is unavailable.".to_owned(),
                    hint: None,
                })?
                .hosting_revision
        }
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
    let response: PlanResponse = send(
        hub,
        ("CatalogueOverridePreview", PREVIEW),
        json!({ "input": proposal }),
    )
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
    let response: PreparedResponse = send(
        hub,
        ("CatalogueOverridePrepare", PREPARE),
        json!({ "input": { "proposal": proposal, "planDigest": plan, "idempotencyKey": idempotency_key } }),
    ).await?;
    let request = response.prepare_catalogue_override;
    if !valid(&request) || !plan_matches(&request.plan, proposal) || request.plan.digest != plan {
        return Err(invalid_receipt());
    }
    Ok(request)
}

pub(crate) async fn status(hub: &Hub, id: Uuid) -> Result<Request, Failure> {
    let response: RequestResponse =
        send(hub, ("CatalogueOverrideReceipt", STATUS), json!({"id": id})).await?;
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

async fn send<R: DeserializeOwned>(
    hub: &Hub,
    (operation_name, query): (&'static str, &'static str),
    variables: serde_json::Value,
) -> Result<R, Failure> {
    Ok(hub
        .send(&QueryBody {
            query,
            operation_name,
            variables,
        })
        .await?)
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
