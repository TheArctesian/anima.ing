use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{MAX_SLOTS, Refusal};
use crate::ANIMA_PORTS;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Slot {
    pub id: String,
    pub label: String,
    pub field: Field,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum Field {
    PublishedPort {
        service: String,
        target: u16,
        default: u16,
        minimum: u16,
        maximum: u16,
    },
    EnvironmentBoolean {
        binding: Binding,
        default: bool,
    },
    EnvironmentInteger {
        binding: Binding,
        default: i32,
        minimum: i32,
        maximum: i32,
    },
    EnvironmentChoice {
        binding: Binding,
        default: String,
        choices: Vec<Choice>,
    },
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(deny_unknown_fields)]
pub struct Binding {
    pub service: String,
    pub key: String,
    pub variable: String,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub id: String,
    pub label: String,
    pub encoded: String,
}

/// The typed request value. Only the manifest determines what each choice serializes.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "SCREAMING_SNAKE_CASE",
    deny_unknown_fields
)]
pub enum Value {
    PublishedPort(u16),
    EnvironmentBoolean(bool),
    EnvironmentInteger(i32),
    EnvironmentChoice(String),
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Change {
    pub slot: String,
    pub value: Value,
}

impl Field {
    #[must_use]
    pub fn default_value(&self) -> Value {
        match self {
            Self::PublishedPort { default, .. } => Value::PublishedPort(*default),
            Self::EnvironmentBoolean { default, .. } => Value::EnvironmentBoolean(*default),
            Self::EnvironmentInteger { default, .. } => Value::EnvironmentInteger(*default),
            Self::EnvironmentChoice { default, .. } => Value::EnvironmentChoice(default.clone()),
        }
    }

    pub(super) fn binding(&self) -> Option<&Binding> {
        match self {
            Self::PublishedPort { .. } => None,
            Self::EnvironmentBoolean { binding, .. }
            | Self::EnvironmentInteger { binding, .. }
            | Self::EnvironmentChoice { binding, .. } => Some(binding),
        }
    }

    /// Resolve an admitted typed setting to its closed environment encoding.
    pub(super) fn encoded(&self, value: &Value) -> Option<String> {
        match (self, value) {
            (Self::EnvironmentBoolean { .. }, Value::EnvironmentBoolean(value)) => {
                Some(value.to_string())
            }
            (
                Self::EnvironmentInteger {
                    minimum, maximum, ..
                },
                Value::EnvironmentInteger(value),
            ) if (minimum..=maximum).contains(&value) => Some(value.to_string()),
            (Self::EnvironmentChoice { choices, .. }, Value::EnvironmentChoice(id)) => choices
                .iter()
                .find(|choice| choice.id == *id)
                .map(|choice| choice.encoded.clone()),
            _ => None,
        }
    }

    pub(super) fn admits(&self, value: &Value) -> bool {
        match (self, value) {
            (
                Self::PublishedPort {
                    minimum, maximum, ..
                },
                Value::PublishedPort(port),
            ) => (minimum..=maximum).contains(&port) && allowed_port(*port),
            _ => self.encoded(value).is_some(),
        }
    }
}

pub(super) fn allowed_port(port: u16) -> bool {
    port >= 1024 && !ANIMA_PORTS.contains(&port)
}

impl Slot {
    fn valid(&self) -> bool {
        use compose_rules::forms::is_name;
        if !is_name(&self.id)
            || !label(&self.label)
            || !self.field.admits(&self.field.default_value())
        {
            return false;
        }
        if let Some(binding) = self.field.binding()
            && (!is_name(&binding.service)
                || !variable(&binding.key)
                || !variable(&binding.variable)
                || crate::example::is_secret_name(&binding.key)
                || crate::example::is_secret_name(&binding.variable))
        {
            return false;
        }
        match &self.field {
            Field::PublishedPort {
                service,
                target,
                minimum,
                maximum,
                ..
            } => is_name(service) && *target != 0 && *minimum >= 1024 && minimum < maximum,
            Field::EnvironmentInteger {
                minimum, maximum, ..
            } => minimum < maximum,
            Field::EnvironmentChoice { choices, .. } => valid_choices(choices),
            Field::EnvironmentBoolean { .. } => true,
        }
    }
}

fn label(text: &str) -> bool {
    !text.trim().is_empty() && text.len() <= 120 && !text.chars().any(char::is_control)
}

fn variable(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= 63
        && text
            .bytes()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_')
}

fn valid_choices(choices: &[Choice]) -> bool {
    let mut identifiers = BTreeSet::new();
    let mut encodings = BTreeSet::new();
    (2..=MAX_SLOTS).contains(&choices.len())
        && choices.iter().all(|choice| {
            compose_rules::forms::is_name(&choice.id)
                && label(&choice.label)
                && !choice.encoded.is_empty()
                && choice.encoded.len() <= 63
                && choice
                    .encoded
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"-_".contains(&byte))
                && identifiers.insert(&choice.id)
                && encodings.insert(&choice.encoded)
        })
}

pub(super) fn validate(slots: &[Slot]) -> Result<(), Refusal> {
    let mut ids = BTreeSet::new();
    let mut ports = BTreeSet::new();
    let mut bindings = BTreeSet::new();
    let mut variables = BTreeSet::new();
    if slots.len() > MAX_SLOTS
        || !slots.iter().all(|slot| {
            slot.valid()
                && ids.insert(&slot.id)
                && match &slot.field {
                    Field::PublishedPort {
                        service, target, ..
                    } => ports.insert((service, target)),
                    field => field.binding().is_some_and(|binding| {
                        bindings.insert((&binding.service, &binding.key))
                            && variables.insert(&binding.variable)
                    }),
                }
        })
    {
        return Err(Refusal::UnreviewedRecipe);
    }
    Ok(())
}
