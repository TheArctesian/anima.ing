use std::fmt::Write as _;

use ::catalogue::overrides::{Change, Compiled, Value, compile};
use async_graphql::{Context, ID, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value as Json, json};
use sha2::{Digest as _, Sha256};

use crate::work::catalogue::overrides::{
    CatalogueOverrideChange, CatalogueOverridePlan, CatalogueOverrideProposalInput,
    CatalogueOverrideValue, CatalogueOverrideValueInput,
};
use crate::{
    api_errors::{ErrorCode, coded, internal, pool},
    fleet::devices,
    ids::DeviceId,
    work::catalogue::{self, Listed},
};

const MAX_NORMALIZED_BYTES: usize = 4096;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct Intent {
    pub entry_id: String,
    pub recipe_revision: String,
    pub device_id: DeviceId,
    pub device_revision: DateTime<Utc>,
    pub changes: Vec<Change>,
    pub digest: String,
}

pub(super) struct Planned {
    pub intent: Intent,
    pub projection: CatalogueOverridePlan,
}

/// Canonical requester input for idempotency, independent of later recipe changes.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Proposal {
    entry_id: String,
    recipe_revision: String,
    device_id: DeviceId,
    changes: Vec<Change>,
}

impl TryFrom<CatalogueOverrideProposalInput> for Proposal {
    type Error = async_graphql::Error;

    fn try_from(input: CatalogueOverrideProposalInput) -> Result<Self> {
        let device_id = input.device_id.parse::<DeviceId>().map_err(|_| bad())?;
        if !compose_rules::forms::is_name(&input.entry_id)
            || !is_digest(&input.recipe_revision)
            || !(1..=16).contains(&input.changes.len())
        {
            return Err(bad());
        }
        let mut changes = input
            .changes
            .into_iter()
            .map(|change| {
                if !compose_rules::forms::is_name(&change.slot) {
                    return Err(bad());
                }
                let value = match change.value {
                    CatalogueOverrideValueInput::PublishedPort(port) => {
                        Value::PublishedPort(u16::try_from(port).map_err(|_| bad())?)
                    }
                    CatalogueOverrideValueInput::EnvironmentBoolean(value) => {
                        Value::EnvironmentBoolean(value)
                    }
                    CatalogueOverrideValueInput::EnvironmentInteger(value) => {
                        Value::EnvironmentInteger(value)
                    }
                    CatalogueOverrideValueInput::EnvironmentChoice(value)
                        if compose_rules::forms::is_name(&value) =>
                    {
                        Value::EnvironmentChoice(value)
                    }
                    CatalogueOverrideValueInput::EnvironmentChoice(_) => return Err(bad()),
                };
                Ok(Change {
                    slot: change.slot,
                    value,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        changes.sort_unstable_by(|left, right| left.slot.cmp(&right.slot));
        if changes.windows(2).any(|pair| pair[0].slot == pair[1].slot) {
            return Err(bad());
        }
        Ok(Self {
            entry_id: input.entry_id,
            recipe_revision: input.recipe_revision,
            device_id,
            changes,
        })
    }
}

impl Proposal {
    pub(super) fn idempotency_digest(&self, plan_digest: &str) -> Result<[u8; 32]> {
        if !is_digest(plan_digest) {
            return Err(bad());
        }
        let mut canonical = String::new();
        write_canonical(
            &json!({ "proposal": self, "planDigest": plan_digest }),
            &mut canonical,
        )?;
        if canonical.len() > MAX_NORMALIZED_BYTES {
            return Err(bad());
        }
        Ok(Sha256::digest(canonical).into())
    }
}

fn is_digest(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

pub(super) async fn plan(ctx: &Context<'_>, proposal: Proposal) -> Result<Planned> {
    let Proposal {
        entry_id,
        recipe_revision,
        device_id,
        changes,
    } = proposal;
    let recipe = exact(&entry_id, &recipe_revision)?;
    let compiled = derivative(recipe, &changes)?;
    let device = devices::get(pool(ctx)?, device_id)
        .await
        .map_err(|error| match error {
            devices::Error::NotFound(_) => {
                coded("That machine is unavailable.", ErrorCode::NotFound)
            }
            other => internal(other),
        })?;

    let digest = digest(recipe, device_id, device.updated_at, &compiled)?;
    let intent = Intent {
        entry_id: recipe.entry.id.clone(),
        recipe_revision: recipe.revision.clone(),
        device_id,
        device_revision: device.updated_at,
        changes: compiled.changes.clone(),
        digest,
    };
    let projection = projection(recipe, &intent, &device.name, compiled)?;
    Ok(Planned { intent, projection })
}

pub(super) fn derivative(recipe: &Listed, changes: &[Change]) -> Result<Compiled> {
    compile(
        &recipe.entry.anima,
        &recipe.compose,
        &recipe.environment,
        changes,
    )
    .map_err(|refusal| coded(refusal.to_string(), ErrorCode::Conflict))
}

pub(super) fn exact(id: &str, revision: &str) -> Result<&'static Listed> {
    let recipe = catalogue::entry(id)
        .filter(|recipe| {
            recipe.tested_with_its_images() && !recipe.entry.anima.override_slots.is_empty()
        })
        .ok_or_else(|| {
            coded(
                "That recipe has no reviewed overrides.",
                ErrorCode::NotFound,
            )
        })?;
    if recipe.revision != revision || !::catalogue::overrides::is_current(id, revision) {
        return Err(coded(
            "The recipe changed. Read the catalogue entry again.",
            ErrorCode::Conflict,
        ));
    }
    Ok(recipe)
}

pub(super) fn projection(
    recipe: &Listed,
    intent: &Intent,
    device_name: &str,
    compiled: Compiled,
) -> Result<CatalogueOverridePlan> {
    let effective = compiled
        .effective
        .into_iter()
        .map(|change| {
            let slot = recipe
                .entry
                .anima
                .override_slots
                .iter()
                .find(|slot| slot.id == change.slot)
                .ok_or_else(bad)?;
            Ok(CatalogueOverrideChange {
                slot: slot.id.clone(),
                label: slot.label.clone(),
                default: CatalogueOverrideValue::declared(slot, slot.field.default_value()),
                effective: CatalogueOverrideValue::declared(slot, change.value),
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(CatalogueOverridePlan {
        digest: intent.digest.clone(),
        entry_id: recipe.entry.id.clone(),
        entry_name: recipe.entry.name.clone(),
        entry_version: recipe.entry.version.clone(),
        recipe_revision: recipe.revision.clone(),
        device_id: ID(intent.device_id.to_string()),
        device_name: device_name.to_owned(),
        image_digests: digests(recipe).into_iter().map(str::to_owned).collect(),
        effective,
        needs_open_to_network: false,
    })
}

fn digests(recipe: &Listed) -> Vec<&str> {
    let mut digests = recipe.image_digests();
    digests.sort_unstable();
    digests
}

pub(super) fn digest(
    recipe: &Listed,
    device_id: DeviceId,
    device_revision: DateTime<Utc>,
    compiled: &Compiled,
) -> Result<String> {
    let plan = json!({
        "version": 1,
        "entryId": recipe.entry.id,
        "recipeRevision": recipe.revision,
        "deviceId": device_id.to_string(),
        "deviceRevision": device_revision.to_rfc3339_opts(chrono::SecondsFormat::Micros, true),
        "changes": compiled.changes,
        "effective": compiled.effective,
        "imageDigests": digests(recipe),
    });
    let mut canonical = String::new();
    write_canonical(&plan, &mut canonical)?;
    if canonical.len() > MAX_NORMALIZED_BYTES {
        return Err(bad());
    }
    let mut hex = String::with_capacity(64);
    for byte in Sha256::digest(canonical.as_bytes()) {
        write!(hex, "{byte:02x}").map_err(internal)?;
    }
    Ok(hex)
}

/// The plan domain has ASCII property names and string values, integral numbers,
/// and booleans only. On that domain this is RFC 8785 canonical JSON.
fn write_canonical(value: &Json, target: &mut String) -> Result<()> {
    match value {
        Json::Object(object) => {
            target.push('{');
            let mut entries: Vec<_> = object.iter().collect();
            entries.sort_unstable_by(|left, right| left.0.cmp(right.0));
            for (index, (key, field)) in entries.into_iter().enumerate() {
                if index != 0 {
                    target.push(',');
                }
                target.push_str(&serde_json::to_string(key).map_err(internal)?);
                target.push(':');
                write_canonical(field, target)?;
            }
            target.push('}');
        }
        Json::Array(items) => {
            target.push('[');
            for (index, item) in items.iter().enumerate() {
                if index != 0 {
                    target.push(',');
                }
                write_canonical(item, target)?;
            }
            target.push(']');
        }
        atom => target.push_str(&atom.to_string()),
    }
    Ok(())
}

fn bad() -> async_graphql::Error {
    coded(
        "Those override settings are invalid.",
        ErrorCode::Validation,
    )
}
