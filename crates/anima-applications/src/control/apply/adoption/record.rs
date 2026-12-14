//! The pure rules of an adoption: the record from the labels of the containers, the comparison
//! of the configuration hashes, and the settings text with the new record (K10 Section 6.4.7).
use std::collections::BTreeMap;

use serde_json::{Value, json};

use super::{Adoption, AdoptionError};
use crate::{forms::is_path, settings};

/// The sentences that the administrator reads at the adoption (K10 Section 6.4.7, R-232, R-235).
pub const NOTICE: [&str; 2] = [
    "Anima can start, stop and update this stack. Anima starts this file as it is at that moment, and does not check if it changed. An update gets the newest images that the stack names and starts them. Anima does not check what those images do, and this stack runs with the rights that its file gives it.",
    "Anima starts this stack with no variable of your shell and with no registry login of yours.",
];

/// One container of the project as the engine gives it: the labels that Compose wrote.
pub(super) struct Seen {
    pub service: String,
    /// `com.docker.compose.project.working_dir`.
    pub folder: String,
    /// `com.docker.compose.project.config_files`: the files, joined with commas.
    pub files: Option<String>,
    /// `com.docker.compose.config-hash`.
    pub hash: Option<String>,
}

/// The folder and the files that each container of the project names, as real paths. Each
/// container must name the same ones: a project started from two places is not one project.
pub(super) fn recorded(
    project: &str,
    seen: &[Seen],
    real: impl Fn(&str) -> Option<String>,
) -> Result<Adoption, AdoptionError> {
    let first = seen.first().ok_or(AdoptionError::NoContainer)?;
    let files = first.files.as_deref().ok_or(AdoptionError::NotOneProject)?;
    if seen
        .iter()
        .any(|other| other.folder != first.folder || other.files.as_deref() != Some(files))
    {
        return Err(AdoptionError::NotOneProject);
    }
    let real_path = |path: &str| {
        real(path)
            .filter(|real| is_path(real))
            .ok_or(AdoptionError::NotAPath)
    };
    Ok(Adoption {
        project: project.to_owned(),
        folder: real_path(&first.folder)?,
        files: files.split(',').map(real_path).collect::<Result<_, _>>()?,
        not_compared: Vec::new(),
    })
}

/// Each container runs the configuration that the recorded files give now: its hash is the hash
/// that Compose computes for its service. Gives the services that have no container, which are
/// not compared.
pub(super) fn compared(
    seen: &[Seen],
    hashes: &BTreeMap<String, String>,
) -> Result<Vec<String>, AdoptionError> {
    for container in seen {
        let hash = container
            .hash
            .as_ref()
            .ok_or_else(|| AdoptionError::NoHash(container.service.clone()))?;
        if hashes.get(&container.service) != Some(hash) {
            return Err(AdoptionError::Changed(container.service.clone()));
        }
    }
    Ok(hashes
        .keys()
        .filter(|service| !seen.iter().any(|container| &container.service == *service))
        .cloned()
        .collect())
}

/// The settings text with the record of the project added to `adoptedProjects`. The result must
/// pass each check of the settings, so a record that the program would refuse is never written.
pub(super) fn with_project(text: &str, adoption: &Adoption) -> Result<String, AdoptionError> {
    if settings::read(text)?
        .adopted_project(&adoption.project)
        .is_some()
    {
        return Err(AdoptionError::AlreadyAdopted);
    }
    let mut value: Value =
        serde_json::from_str(text).map_err(|_| settings::SettingsFault::NotJson)?;
    value
        .get_mut("adoptedProjects")
        .and_then(Value::as_array_mut)
        .ok_or(settings::SettingsFault::NotJson)?
        .push(json!({
            "name": adoption.project,
            "folder": adoption.folder,
            "files": adoption.files,
        }));
    let text = format!(
        "{}\n",
        serde_json::to_string_pretty(&value).map_err(|_| settings::SettingsFault::NotJson)?
    );
    settings::read(&text)?;
    Ok(text)
}
