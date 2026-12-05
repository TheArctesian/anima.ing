//! The machine's `model-work.json` (Section 10.1); only the owner of the machine writes it, not the hub.

use serde_json::{Map, Value};

use super::names::{Actor, is_source_name};
use crate::wire::{MODEL_TYPES, WorkType};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MachineSettings {
    /// Start each runtime in an isolation (Section 9; default off, R-346).
    pub sandbox: bool,
    /// Check each LFS hash against Hugging Face too (Section 7; default off, R-339).
    pub second_hash: bool,
    /// The lowest age of a revision in days; 0 is no check (Section 7).
    pub revision_age_days: u32,
    /// The organisations that a pull may name (Section 7); `None`, the default, is each
    /// organisation (R-NEW-modelopen). A list that the owner of the machine writes is stricter.
    pub organisations: Option<Vec<String>>,
    /// The types that the machine takes from an item whose actor is `Agent` (Section 3).
    pub agent_types: Vec<WorkType>,
    /// Read the folders of other model programs for found models (Section 10.2; default on, R-443).
    pub find_models: bool,
    /// The absolute folders that the owner of the machine adds to the walk (Section 10.1, R-444).
    pub model_folders: Vec<String>,
}

/// The most folders that `modelFolders` may name (Section 10.1).
pub const MAX_MODEL_FOLDERS: usize = 16;

/// An absolute folder with no `.`, `..` or empty part, at most 4096 bytes, as `modelFolders` holds.
#[must_use]
pub fn is_model_folder(path: &str) -> bool {
    let Some(rest) = path.strip_prefix('/') else {
        return false;
    };
    path.len() <= 4096
        && !path.contains('\0')
        && (rest.is_empty()
            || rest
                .split('/')
                .all(|part| !part.is_empty() && part != "." && part != ".."))
}

impl Default for MachineSettings {
    fn default() -> Self {
        Self {
            sandbox: false,
            second_hash: false,
            revision_age_days: 0,
            organisations: None,
            agent_types: MODEL_TYPES.to_vec(),
            find_models: true,
            model_folders: Vec::new(),
        }
    }
}

/// Why `model-work.json` does not read. The daemon then takes no model item.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SettingsError {
    #[error("model-work.json is not a JSON object")]
    NotObject,
    #[error("model-work.json has a member that is not a setting: {0}")]
    Unknown(&'static str),
    #[error("model-work.json has a value of the wrong type or range for {0}")]
    Value(&'static str),
}

const MEMBERS: [&str; 7] = [
    "sandbox",
    "secondHash",
    "revisionAgeDays",
    "organisations",
    "agentTypes",
    "findModels",
    "modelFolders",
];

fn words<T>(
    value: &Value,
    name: &'static str,
    read: impl Fn(&str) -> Option<T>,
) -> Result<Vec<T>, SettingsError> {
    let list = value.as_array().ok_or(SettingsError::Value(name))?;
    list.iter()
        .map(|word| {
            word.as_str()
                .and_then(&read)
                .ok_or(SettingsError::Value(name))
        })
        .collect()
}

fn flag(object: &Map<String, Value>, name: &'static str) -> Result<Option<bool>, SettingsError> {
    object
        .get(name)
        .map(|value| value.as_bool().ok_or(SettingsError::Value(name)))
        .transpose()
}

impl MachineSettings {
    /// # Errors
    /// [`SettingsError`] for a text that is not an object of the seven settings.
    pub fn parse(text: &str) -> Result<Self, SettingsError> {
        let value: Value = serde_json::from_str(text).map_err(|_| SettingsError::NotObject)?;
        let object = value.as_object().ok_or(SettingsError::NotObject)?;
        if object.keys().any(|key| !MEMBERS.contains(&key.as_str())) {
            return Err(SettingsError::Unknown("a member"));
        }
        let mut settings = Self::default();
        settings.sandbox = flag(object, "sandbox")?.unwrap_or(settings.sandbox);
        settings.second_hash = flag(object, "secondHash")?.unwrap_or(settings.second_hash);
        if let Some(days) = object.get("revisionAgeDays") {
            let days = days.as_u64().and_then(|days| u32::try_from(days).ok());
            settings.revision_age_days = days.ok_or(SettingsError::Value("revisionAgeDays"))?;
        }
        if let Some(list) = object.get("organisations").filter(|list| !list.is_null()) {
            let read = |name: &str| is_source_name(name).then(|| name.to_owned());
            settings.organisations = Some(words(list, "organisations", read)?);
        }
        if let Some(list) = object.get("agentTypes") {
            let read = |name: &str| WorkType::parse(name).filter(|kind| kind.is_model());
            settings.agent_types = words(list, "agentTypes", read)?;
        }
        settings.find_models = flag(object, "findModels")?.unwrap_or(settings.find_models);
        if let Some(list) = object.get("modelFolders") {
            let read = |path: &str| is_model_folder(path).then(|| path.to_owned());
            let folders = words(list, "modelFolders", read)?;
            if folders.len() > MAX_MODEL_FOLDERS {
                return Err(SettingsError::Value("modelFolders"));
            }
            settings.model_folders = folders;
        }
        Ok(settings)
    }

    /// The hub writes `actor`, so this limits an honest hub only (Section 3, R-326).
    #[must_use]
    pub fn actor_permits(&self, actor: Actor, work_type: WorkType) -> bool {
        actor != Actor::Agent || self.agent_types.contains(&work_type)
    }

    /// True with no list, else when the owner's list names the organisation, in any case; an
    /// empty list refuses each organisation (Section 7).
    #[must_use]
    pub fn organisation_permitted(&self, organisation: &str) -> bool {
        self.organisations.as_ref().is_none_or(|list| {
            list.iter()
                .any(|name| name.eq_ignore_ascii_case(organisation))
        })
    }

    /// The values as `model_report` gives them (Section 10.1).
    #[must_use]
    pub fn to_json(&self) -> Value {
        serde_json::json!({
            "sandbox": self.sandbox,
            "secondHash": self.second_hash,
            "revisionAgeDays": self.revision_age_days,
            "organisations": self.organisations,
            "agentTypes": self.agent_types.iter().map(|kind| kind.as_str()).collect::<Vec<_>>(),
            "findModels": self.find_models,
            "modelFolders": self.model_folders,
        })
    }
}
