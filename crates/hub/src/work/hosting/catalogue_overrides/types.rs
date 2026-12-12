#![expect(
    clippy::unused_async_trait_impl,
    reason = "the async-graphql derives generate async trait impls"
)]

use async_graphql::{Enum, ID, InputObject, OneofObject, SimpleObject, Union};
use catalogue::overrides::{Field, Slot, Value};
use serde::{Deserialize, Serialize};

#[derive(InputObject)]
pub(super) struct CatalogueOverrideProposalInput {
    pub entry_id: String,
    pub recipe_revision: String,
    pub device_id: ID,
    pub changes: Vec<CatalogueOverrideChangeInput>,
}

#[derive(InputObject)]
pub(super) struct CatalogueOverrideChangeInput {
    pub slot: String,
    pub value: CatalogueOverrideValueInput,
}

#[derive(OneofObject)]
pub(super) enum CatalogueOverrideValueInput {
    PublishedPort(i32),
    EnvironmentBoolean(bool),
    EnvironmentInteger(i32),
    EnvironmentChoice(String),
}

#[derive(Clone, Copy, PartialEq, Eq, Enum)]
enum CatalogueOverrideKind {
    PublishedPort,
    EnvironmentBoolean,
    EnvironmentInteger,
    EnvironmentChoice,
}

#[derive(SimpleObject)]
struct CatalogueOverrideChoice {
    id: String,
    label: String,
}

#[derive(SimpleObject)]
pub(crate) struct CatalogueOverrideSlot {
    id: String,
    label: String,
    kind: CatalogueOverrideKind,
    default: CatalogueOverrideValue,
    minimum: Option<i32>,
    maximum: Option<i32>,
    choices: Vec<CatalogueOverrideChoice>,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum, Deserialize, Serialize)]
enum CatalogueOverridePortProtocol {
    Tcp,
}

#[derive(Clone, Copy, PartialEq, Eq, Enum, Deserialize, Serialize)]
enum CatalogueOverrideBindScope {
    LoopbackIpv4,
}

#[derive(SimpleObject, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CatalogueOverridePortValue {
    service: String,
    published_port: i32,
    container_port: i32,
    protocol: CatalogueOverridePortProtocol,
    bind_scope: CatalogueOverrideBindScope,
}

#[derive(SimpleObject, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CatalogueOverrideBooleanValue {
    enabled: bool,
}

#[derive(SimpleObject, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CatalogueOverrideIntegerValue {
    number: i32,
}

#[derive(SimpleObject, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CatalogueOverrideChoiceValue {
    choice: String,
}

#[derive(Union, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) enum CatalogueOverrideValue {
    Port(CatalogueOverridePortValue),
    Boolean(CatalogueOverrideBooleanValue),
    Integer(CatalogueOverrideIntegerValue),
    Choice(CatalogueOverrideChoiceValue),
}

#[derive(SimpleObject, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CatalogueOverrideChange {
    pub slot: String,
    pub label: String,
    pub default: CatalogueOverrideValue,
    pub effective: CatalogueOverrideValue,
}

#[derive(SimpleObject, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct CatalogueOverridePlan {
    pub digest: String,
    pub entry_id: String,
    pub entry_name: String,
    pub entry_version: String,
    pub recipe_revision: String,
    pub device_id: ID,
    pub device_name: String,
    pub image_digests: Vec<String>,
    pub effective: Vec<CatalogueOverrideChange>,
    pub needs_open_to_network: bool,
}

impl CatalogueOverrideValue {
    pub(super) fn declared(slot: &Slot, value: Value) -> Self {
        match value {
            Value::PublishedPort(port) => {
                let Field::PublishedPort {
                    service, target, ..
                } = &slot.field
                else {
                    unreachable!("validated override settings match their manifest");
                };
                Self::Port(CatalogueOverridePortValue {
                    service: service.clone(),
                    published_port: i32::from(port),
                    container_port: i32::from(*target),
                    protocol: CatalogueOverridePortProtocol::Tcp,
                    bind_scope: CatalogueOverrideBindScope::LoopbackIpv4,
                })
            }
            Value::EnvironmentBoolean(enabled) => {
                Self::Boolean(CatalogueOverrideBooleanValue { enabled })
            }
            Value::EnvironmentInteger(number) => {
                Self::Integer(CatalogueOverrideIntegerValue { number })
            }
            Value::EnvironmentChoice(choice) => {
                Self::Choice(CatalogueOverrideChoiceValue { choice })
            }
        }
    }
}

impl From<&Slot> for CatalogueOverrideSlot {
    fn from(slot: &Slot) -> Self {
        let (kind, minimum, maximum, choices) = match &slot.field {
            Field::PublishedPort {
                minimum, maximum, ..
            } => (
                CatalogueOverrideKind::PublishedPort,
                Some(i32::from(*minimum)),
                Some(i32::from(*maximum)),
                Vec::new(),
            ),
            Field::EnvironmentBoolean { .. } => (
                CatalogueOverrideKind::EnvironmentBoolean,
                None,
                None,
                Vec::new(),
            ),
            Field::EnvironmentInteger {
                minimum, maximum, ..
            } => (
                CatalogueOverrideKind::EnvironmentInteger,
                Some(*minimum),
                Some(*maximum),
                Vec::new(),
            ),
            Field::EnvironmentChoice { choices, .. } => (
                CatalogueOverrideKind::EnvironmentChoice,
                None,
                None,
                choices
                    .iter()
                    .map(|choice| CatalogueOverrideChoice {
                        id: choice.id.clone(),
                        label: choice.label.clone(),
                    })
                    .collect(),
            ),
        };
        Self {
            id: slot.id.clone(),
            label: slot.label.clone(),
            kind,
            default: CatalogueOverrideValue::declared(slot, slot.field.default_value()),
            minimum,
            maximum,
            choices,
        }
    }
}
