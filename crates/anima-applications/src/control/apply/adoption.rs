//! The adoption of a Compose project at the machine (contract K10 Section 6.4.7, task H16, R-211):
//! the administrator names a project that Anima did not install, and the applications program
//! records the real paths of its folder and files after it compared the configuration of each
//! running service with its Compose file. Anima never changes a file of the project.
mod record;
#[cfg(test)]
mod tests;

use std::{
    path::Path,
    time::{Duration, Instant},
};

use crate::{
    execution::{Fault, files::Store},
    forms::is_project_name,
    plan::Project,
    settings::{LARGEST_SETTINGS, SettingsFault},
    startup::{self, Files, Ready},
};

use super::observe;

pub use record::NOTICE;

/// The longest time that the reads of the engine and of Compose take together.
const READS: Duration = Duration::from_secs(60);

#[derive(Debug, thiserror::Error)]
pub enum AdoptionError {
    #[error(
        "a project name is 1 to 63 characters of a to z, 0 to 9, - and _, starts with a letter or a digit, and does not start with anima-"
    )]
    Name,
    #[error("the settings already adopt this project")]
    AlreadyAdopted,
    #[error("the engine has no container of this project")]
    NoContainer,
    #[error("the containers of this project name different folders or different Compose files")]
    NotOneProject,
    #[error("a folder or a Compose file of this project is not a real path on this machine")]
    NotAPath,
    #[error(
        "the service {0:?} does not run the configuration that its Compose file gives now: start the project again at the machine, then adopt it"
    )]
    Changed(String),
    #[error(
        "the container of the service {0:?} has no configuration hash, so it cannot be compared"
    )]
    NoHash(String),
    #[error("Compose did not give the configuration hash of each service")]
    Unreadable,
    #[error(transparent)]
    Settings(#[from] SettingsFault),
    #[error(transparent)]
    Startup(#[from] startup::Error),
    #[error(transparent)]
    Execution(#[from] Fault),
}

/// What the adoption records, and the services that have no container and so were not compared.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Adoption {
    pub project: String,
    pub folder: String,
    pub files: Vec<String>,
    pub not_compared: Vec<String>,
}

/// Reads the project from the engine and checks it. It records nothing.
///
/// # Errors
/// A name that cannot be adopted, settings or paths that the program does not trust, a project
/// that is already adopted, or a project whose running configuration is not its Compose file.
pub fn examine(files: &Files<'_>, project: &str) -> Result<Adoption, AdoptionError> {
    named(project)?;
    examined(&startup::check(files)?, project)
}

/// Examines the project again, then adds its record to `adoptedProjects` of the settings file.
/// The running program reads the new list when it starts again.
///
/// # Errors
/// Each error of [`examine`], or settings that cannot be read or written.
pub fn adopt(files: &Files<'_>, project: &str) -> Result<Adoption, AdoptionError> {
    named(project)?;
    let ready = startup::check(files)?;
    let adoption = examined(&ready, project)?;
    let store = Store::open(Path::new(&ready.paths().root))?;
    let settings = files.settings.to_str().ok_or(Fault::UnsafePlan)?;
    let text = store.read_small_file(settings, LARGEST_SETTINGS as u64)?;
    let text = std::str::from_utf8(&text).map_err(|_| SettingsFault::NotJson)?;
    store.write(settings, record::with_project(text, &adoption)?.as_bytes())?;
    Ok(adoption)
}

/// Section 6.4.3: a project of Anima is never adopted.
fn named(project: &str) -> Result<(), AdoptionError> {
    (is_project_name(project) && !project.starts_with("anima-"))
        .then_some(())
        .ok_or(AdoptionError::Name)
}

fn examined(ready: &Ready, project: &str) -> Result<Adoption, AdoptionError> {
    if ready.settings().adopted_project(project).is_some() {
        return Err(AdoptionError::AlreadyAdopted);
    }
    let deadline = Instant::now() + READS;
    let paths = ready.paths();
    let seen: Vec<_> = observe::cutover_containers(paths, project, deadline)?
        .into_iter()
        .map(|container| record::Seen {
            service: container.service,
            folder: container.folder,
            files: container.final_form,
            hash: container.config_hash,
        })
        .collect();
    let mut adoption = record::recorded(project, &seen, real)?;
    let recorded = Project {
        name: project,
        folder: &adoption.folder,
        files: &adoption.files,
    };
    let hashes =
        observe::service_hashes(paths, &recorded, deadline)?.ok_or(AdoptionError::Unreadable)?;
    adoption.not_compared = record::compared(&seen, &hashes)?;
    Ok(adoption)
}

/// The real path, with each link followed, as K10 Section 6.4.7 records it.
fn real(path: &str) -> Option<String> {
    std::fs::canonicalize(path)
        .ok()
        .and_then(|real| real.to_str().map(str::to_owned))
}
