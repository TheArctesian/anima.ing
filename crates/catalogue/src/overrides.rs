//! Reviewed structured changes for a new, volume-free Catalogue application.

mod document;
mod environment;
mod manifest;
mod revision;

pub use manifest::{Binding, Change, Choice, Field, Slot, Value};
pub use revision::{is_current, recipe_revision};

use std::collections::BTreeMap;

use compose_rules::{Checked, Settings};
use thiserror::Error;

use crate::{
    entry::{Anima, Class, Kind},
    file,
};

const MAX_SLOTS: usize = 16;
const MAX_METADATA: usize = 4096;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Port {
    pub service: String,
    pub target: u16,
    pub published: u16,
}

/// Compiled private install files and the exact typed public projection.
pub struct Compiled {
    pub compose: String,
    pub environment: String,
    pub changes: Vec<Change>,
    pub effective: Vec<Change>,
    pub ports: Vec<Port>,
}

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum Refusal {
    #[error("This recipe has no eligible reviewed override manifest.")]
    UnreviewedRecipe,
    #[error("Those override settings are invalid or unchanged.")]
    InvalidChanges,
    #[error("This override recipe requires unsupported storage or machine access.")]
    UnsupportedRecipe,
    #[error("The override derivative failed portable checks.")]
    InvalidFiles,
}

pub(crate) fn validate_recipe(
    anima: &Anima,
    compose: &str,
    environment_file: &str,
) -> Result<(), Refusal> {
    let checked = source(anima, compose, environment_file)?;
    validate_fields(anima, &checked, environment_file)
}

fn source(anima: &Anima, compose: &str, environment_file: &str) -> Result<Checked, Refusal> {
    if anima.override_slots.is_empty() {
        return Err(Refusal::UnreviewedRecipe);
    }
    if anima.class != Class::Application
        || anima.kind != Kind::Application
        || anima.origin.is_some()
        || anima.database.is_some()
        || !anima.marks.is_empty()
        || !anima.volumes.is_empty()
        || !anima.optional.is_empty()
    {
        return Err(Refusal::UnsupportedRecipe);
    }
    manifest::validate(&anima.override_slots)?;
    compose_rules::check(compose, environment_file, &Settings::default())
        .map_err(|_| Refusal::InvalidFiles)
}

fn validate_fields(
    anima: &Anima,
    checked: &Checked,
    environment_file: &str,
) -> Result<(), Refusal> {
    let ports = document::ports(&checked.unfilled)?;
    for slot in &anima.override_slots {
        if let Field::PublishedPort {
            service,
            target,
            default,
            ..
        } = &slot.field
        {
            if !ports.iter().any(|port| {
                port.service == *service && port.target == *target && port.published == *default
            }) {
                return Err(Refusal::UnreviewedRecipe);
            }
        } else {
            environment::validate(slot, anima, &checked.unfilled, environment_file)?;
        }
    }
    Ok(())
}

fn normalize(slots: &[Slot], changes: &[Change]) -> Result<(Vec<Change>, Vec<Change>), Refusal> {
    if changes.is_empty()
        || changes.len() > MAX_SLOTS
        || serde_json::to_vec(changes).map_or(true, |bytes| bytes.len() > MAX_METADATA)
    {
        return Err(Refusal::InvalidChanges);
    }
    let mut input: BTreeMap<&str, &Value> = changes
        .iter()
        .map(|change| (change.slot.as_str(), &change.value))
        .collect();
    if input.len() != changes.len() {
        return Err(Refusal::InvalidChanges);
    }
    let mut sorted: Vec<_> = slots.iter().collect();
    sorted.sort_unstable_by(|left, right| left.id.cmp(&right.id));
    let mut selected = Vec::with_capacity(changes.len());
    let mut effective = Vec::with_capacity(slots.len());
    for slot in sorted {
        let default = slot.field.default_value();
        let value = match input.remove(slot.id.as_str()) {
            Some(value) if slot.field.admits(value) => value.clone(),
            Some(_) => return Err(Refusal::InvalidChanges),
            None => default.clone(),
        };
        let setting = Change {
            slot: slot.id.clone(),
            value,
        };
        if setting.value != default {
            selected.push(setting.clone());
        }
        effective.push(setting);
    }
    if !input.is_empty() || selected.is_empty() {
        return Err(Refusal::InvalidChanges);
    }
    Ok((selected, effective))
}

/// Derive only reviewed fields and prove the resulting checked Compose document
/// equals the expected base plus those exact changes.
///
/// # Errors
/// The recipe, typed manifest, changes or derivative prove ineligible.
pub fn compile(
    anima: &Anima,
    compose: &str,
    environment_file: &str,
    input: &[Change],
) -> Result<Compiled, Refusal> {
    let checked = source(anima, compose, environment_file)?;
    validate_fields(anima, &checked, environment_file)?;
    let (changes, effective) = normalize(&anima.override_slots, input)?;
    let mut expected = checked.document;
    let mut unfilled = checked.unfilled;
    let mut environment = environment_file.to_owned();
    let mut port_changed = false;
    for change in &changes {
        let field = &anima
            .override_slots
            .iter()
            .find(|slot| slot.id == change.slot)
            .ok_or(Refusal::InvalidChanges)?
            .field;
        if let (
            Field::PublishedPort {
                service, target, ..
            },
            Value::PublishedPort(port),
        ) = (field, &change.value)
        {
            document::replace_port(&mut unfilled, service, *target, *port)?;
            document::replace_port(&mut expected, service, *target, *port)?;
            port_changed = true;
        } else {
            environment::replace(field, &change.value, &mut expected, &mut environment)?;
        }
    }
    let compose = if port_changed {
        document::render(&unfilled)?
    } else {
        compose.to_owned()
    };
    compose_rules::check_portable(&compose, &environment).map_err(|_| Refusal::InvalidFiles)?;
    let derived = compose_rules::check(&compose, &environment, &Settings::default())
        .map_err(|_| Refusal::InvalidFiles)?;
    if derived.unfilled != unfilled
        || derived.document != expected
        || !file::check(anima, &compose, &environment).is_empty()
        || !crate::example::check(&environment, &anima.generated).is_empty()
    {
        return Err(Refusal::InvalidFiles);
    }
    let ports = document::ports(&derived.document)?;
    Ok(Compiled {
        compose,
        environment,
        changes,
        effective,
        ports,
    })
}
