//! Names and paths at the source. The source is hostile: a name can be any text.
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};

use crate::{Error, Result};

/// The most bytes that a name may have on the drive of this server.
const NAME_BYTES: usize = 255;
const PATH_BYTES: usize = 4000;
/// Folders inside each other. Each one keeps two files open during a copy.
pub const DEPTH: usize = 128;
/// The start of the name of our private folder inside a shared folder.
pub const STAGING: &str = ".anima-bring-";

/// Whether a name can be kept as it is, and shown to a person.
#[must_use]
pub fn works(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && name.len() <= NAME_BYTES
        && !name.starts_with(STAGING)
        && !name
            .chars()
            .any(|letter| letter.is_control() || letter == '/')
}

/// A path at the source, as `browse` shows it. On a server the first name is the share.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct SourcePath(String);

impl SourcePath {
    /// Everything at the top of a drive, also the loose files.
    #[must_use]
    pub const fn whole() -> Self {
        Self(String::new())
    }

    #[must_use]
    pub const fn is_whole(&self) -> bool {
        self.0.is_empty()
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The first name, and the rest or `.`.
    #[must_use]
    pub fn split(&self) -> (&str, &str) {
        self.0.split_once('/').unwrap_or((&self.0, "."))
    }

    #[must_use]
    pub fn last(&self) -> &str {
        self.0.rsplit('/').next().unwrap_or(&self.0)
    }

    #[must_use]
    pub fn is_below(&self, above: &Self) -> bool {
        if above.is_whole() {
            return !self.is_whole();
        }
        self.0
            .strip_prefix(&above.0)
            .is_some_and(|rest| rest.starts_with('/'))
    }
}

impl TryFrom<String> for SourcePath {
    type Error = Error;

    fn try_from(text: String) -> Result<Self> {
        let deep = text.split('/').count() > DEPTH;
        if text.len() > PATH_BYTES || deep || !text.split('/').all(works) {
            return Err(Error::BadPath("This path cannot be used."));
        }
        Ok(Self(text))
    }
}

impl From<SourcePath> for String {
    fn from(path: SourcePath) -> Self {
        path.0
    }
}

/// The path of a choice, which alone can be the whole drive.
fn chosen<'de, D: Deserializer<'de>>(input: D) -> std::result::Result<SourcePath, D::Error> {
    let text = String::deserialize(input)?;
    if text.is_empty() {
        return Ok(SourcePath::whole());
    }
    text.try_into().map_err(D::Error::custom)
}

/// One folder that a person ticked, without the parts that the person left out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pick {
    #[serde(deserialize_with = "chosen")]
    pub path: SourcePath,
    #[serde(default)]
    pub skip: Vec<SourcePath>,
}

const PICKS: usize = 100;
const SKIPS: usize = 1000;

/// # Errors
/// The list is empty or too long, or two entries would meet in the shared folder.
pub fn require_apart(picks: &[Pick]) -> Result<()> {
    if picks.is_empty() {
        return Err(Error::BadRequest("Choose at least one folder."));
    }
    if picks.len() > PICKS || picks.iter().map(|pick| pick.skip.len()).sum::<usize>() > SKIPS {
        return Err(Error::TooMany(
            "Choose at most 100 folders and 1000 parts to leave out.",
        ));
    }
    let outside = |pick: &Pick| pick.skip.iter().any(|part| !part.is_below(&pick.path));
    if picks.iter().any(outside) {
        return Err(Error::BadPath(
            "A part to leave out must be inside its folder.",
        ));
    }
    for (index, pick) in picks.iter().enumerate() {
        for other in &picks[..index] {
            if pick.path.is_below(&other.path) || other.path.is_below(&pick.path) {
                return Err(Error::BadPath("One chosen folder is inside another."));
            }
            if pick.path.last().to_lowercase() == other.path.last().to_lowercase() {
                return Err(Error::BadPath("Two chosen folders have the same name."));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(text: &str) -> Result<SourcePath> {
        text.to_owned().try_into()
    }

    fn pick(folder: &str, skip: &[&str]) -> Pick {
        Pick {
            path: path(folder).unwrap(),
            skip: skip.iter().map(|part| path(part).unwrap()).collect(),
        }
    }

    #[test]
    fn a_path_cannot_leave_the_source() {
        for bad in [
            "",
            "/",
            "/etc",
            "a//b",
            "..",
            "a/../b",
            "./a",
            "a/",
            "a\0b",
            "a\nb",
            ".anima-bring-x",
        ] {
            assert!(path(bad).is_err(), "{bad:?}");
        }
        assert!(path("a/".repeat(200).trim_end_matches('/')).is_err());
        assert!(path(&"é".repeat(128)).is_err(), "256 bytes");
        assert_eq!(
            path("Photos/2019: Rome").unwrap().split(),
            ("Photos", "2019: Rome")
        );
        assert_eq!(path("Photos").unwrap().split(), ("Photos", "."));
    }

    #[test]
    fn a_whole_drive_is_the_only_choice() {
        let whole = |skip: &str| -> Pick {
            serde_json::from_value(serde_json::json!({ "path": "", "skip": [skip] })).unwrap()
        };
        require_apart(&[whole("films/old")]).unwrap();
        let both = require_apart(&[whole("films"), pick("photos", &[])]);
        assert_eq!(both.unwrap_err().code(), "bad_path");
        let bad = serde_json::json!({ "path": "", "skip": [""] });
        assert!(serde_json::from_value::<Pick>(bad).is_err());
    }

    #[test]
    fn two_choices_never_meet_in_the_shared_folder() {
        assert_eq!(
            require_apart(&[pick("a/b", &["a/b/c"]), pick("a/d", &[])]),
            Ok(())
        );
        assert!(require_apart(&[]).is_err());
        assert!(require_apart(&[pick("a", &[]), pick("a/b", &[])]).is_err());
        assert!(require_apart(&[pick("a/x", &[]), pick("b/X", &[])]).is_err());
        assert!(require_apart(&[pick("a", &["b"])]).is_err());
        assert!(require_apart(&[pick("a", &["a"])]).is_err());
        let many: Vec<_> = (0..101).map(|n| pick(&n.to_string(), &[])).collect();
        assert!(matches!(require_apart(&many), Err(Error::TooMany(_))));
    }
}
