//! Releases that fell back, or that did not start, are never tried again automatically (OS5-A2).
//! A person can still download and activate one. The list is kept apart from the update state,
//! so that a later staging does not erase it, and an older generation that does not know the
//! file ignores it.
use crate::{Result, state};
use serde::{Deserialize, Serialize};
use std::path::Path;

const RECORD: &str = "/persist/anima-updates/quarantine.json";
const LIMIT: usize = 32;

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Quarantine {
    schema: u32,
    versions: Vec<String>,
}

/// The list with `version` added last; the oldest entries go first when it is full.
fn with(mut versions: Vec<String>, version: &str) -> Vec<String> {
    versions.retain(|known| known != version);
    versions.push(version.to_owned());
    let excess = versions.len().saturating_sub(LIMIT);
    versions.drain(..excess);
    versions
}

fn read() -> Result<Vec<String>> {
    match state::read_bounded(Path::new(RECORD), 4096) {
        Ok(bytes) => Ok(serde_json::from_slice::<Quarantine>(&bytes)?.versions),
        Err(crate::Error::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
            Ok(Vec::new())
        }
        Err(error) => Err(error),
    }
}

/// # Errors
/// The record could not be read or saved.
pub fn add(version: &str) -> Result<()> {
    let record = Quarantine {
        schema: 1,
        versions: with(read()?, version),
    };
    state::atomic(Path::new(RECORD), &serde_json::to_vec(&record)?)
}

/// # Errors
/// The record could not be read. An unreadable record holds every automatic activation.
pub fn holds(version: &str) -> Result<bool> {
    Ok(read()?.iter().any(|known| known == version))
}

#[cfg(test)]
mod tests {
    use super::with;

    #[test]
    fn a_version_is_kept_once_and_the_list_stays_bounded() {
        let mut versions = Vec::new();
        for index in 0..40 {
            versions = with(versions, &format!("2026120100{index:04}"));
        }
        versions = with(versions, "20261201000039");
        assert_eq!(versions.len(), 32);
        assert_eq!(versions.last().map(String::as_str), Some("20261201000039"));
        assert_eq!(
            versions.iter().filter(|v| *v == "20261201000039").count(),
            1
        );
        assert!(!versions.contains(&"20261201000000".to_owned()));
    }
}
