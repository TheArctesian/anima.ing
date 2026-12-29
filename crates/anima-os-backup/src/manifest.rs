//! `manifest.json`: what a copy holds and what was left out. It travels inside the copy, so a
//! replacement server can read it with only the key.
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{durable, failure::Failure, thing::Thing};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Manifest {
    version: Version,
    pub thing: Thing,
    pub parts: Vec<Part>,
    pub left_out: Vec<LeftOut>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u32", into = "u32")]
struct Version;

impl TryFrom<u32> for Version {
    type Error = &'static str;

    fn try_from(version: u32) -> Result<Self, Self::Error> {
        (version == 1)
            .then_some(Self)
            .ok_or("This copy was made by a different version.")
    }
}

impl From<Version> for u32 {
    fn from(_: Version) -> Self {
        1
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Part {
    pub name: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LeftOut {
    pub name: String,
    pub why: String,
    /// The person or the recipe chose this. A part that failed is not intended.
    pub intended: bool,
}

impl Manifest {
    #[must_use]
    pub const fn new(thing: Thing, parts: Vec<Part>, left_out: Vec<LeftOut>) -> Self {
        Self {
            version: Version,
            thing,
            parts,
            left_out,
        }
    }

    #[must_use]
    pub fn is_complete(&self) -> bool {
        !self.parts.is_empty() && self.left_out.iter().all(|part| part.intended)
    }

    /// # Errors
    /// The file cannot be written.
    pub fn write(&self, path: &Path) -> Result<(), Failure> {
        serde_json::to_vec_pretty(self)
            .map_err(std::io::Error::from)
            .and_then(|bytes| durable::replace(path, &bytes))
            .map_err(|_| Failure::internal("The contents list of the copy could not be written."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest(left_out: Vec<LeftOut>) -> Manifest {
        let part = Part {
            name: "files".into(),
            bytes: 4,
        };
        Manifest::new("app:photos".parse().unwrap(), vec![part], left_out)
    }

    #[test]
    fn only_an_intended_gap_leaves_the_copy_complete() {
        let gap = |intended| LeftOut {
            name: "cache".into(),
            why: "cache".into(),
            intended,
        };
        assert!(manifest(vec![gap(true)]).is_complete());
        assert!(!manifest(vec![gap(true), gap(false)]).is_complete());
        assert!(!Manifest::new("server".parse().unwrap(), vec![], vec![]).is_complete());
    }

    #[test]
    fn a_manifest_of_another_version_is_refused() {
        let mut written = serde_json::to_value(manifest(vec![])).unwrap();
        assert_eq!(written["version"], 1);
        assert!(serde_json::from_value::<Manifest>(written.clone()).is_ok());
        written["version"] = 2.into();
        assert!(serde_json::from_value::<Manifest>(written).is_err());
    }
}
