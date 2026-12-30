use crate::Error;
use serde::{Deserialize, Serialize};
use std::fmt;

const NAME_LIMIT: usize = 48;
const SUBJECT_LIMIT: usize = 120;

/// A fixed word such as an owner, a kind, a step or an error code. It is safe as a file name.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "String")]
pub struct Name(String);

impl Name {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Name {
    type Error = Error;

    fn try_from(text: String) -> Result<Self, Error> {
        let allowed = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
        if text.len() <= NAME_LIMIT
            && text.starts_with(|first: char| first.is_ascii_lowercase())
            && text.bytes().all(allowed)
        {
            Ok(Self(text))
        } else {
            Err(Error::Name)
        }
    }
}

impl TryFrom<&str> for Name {
    type Error = Error;

    fn try_from(text: &str) -> Result<Self, Error> {
        text.to_owned().try_into()
    }
}

impl fmt::Display for Name {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// What the work is about, in plain text for a person. It can hold a private name.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(try_from = "String")]
pub struct Subject(String);

impl Subject {
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Subject {
    type Error = Error;

    fn try_from(text: String) -> Result<Self, Error> {
        let characters = text.chars().count();
        if (1..=SUBJECT_LIMIT).contains(&characters) && !text.chars().any(misleads) {
            Ok(Self(text))
        } else {
            Err(Error::Subject)
        }
    }
}

impl TryFrom<&str> for Subject {
    type Error = Error;

    fn try_from(text: &str) -> Result<Self, Error> {
        text.to_owned().try_into()
    }
}

/// Control characters, and the marks that change the direction in which text is shown.
fn misleads(character: char) -> bool {
    character.is_control()
        || matches!(character, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_cannot_leave_the_folder_or_mislead() {
        for bad in ["", "..", "a/b", "/etc", "Drives", "1st", "a b", "a.b", "é"] {
            assert!(Name::try_from(bad).is_err(), "{bad:?}");
        }
        assert!(Name::try_from("a".repeat(49)).is_err());
        for bad in ["", "line\nbreak", "\u{1b}[31m", "photo\u{202e}gpj.exe"] {
            assert!(Subject::try_from(bad).is_err(), "{bad:?}");
        }
        assert!(Subject::try_from("é".repeat(121)).is_err());
        assert!(Subject::try_from("Photos of Zoë").is_ok());
    }
}
