//! The names of what is copied and of a stored copy. Both reach restic as arguments, so their
//! alphabets are closed: restic splits a tag at a comma, and reads "latest" as a copy.
use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};

use crate::failure::Failure;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Thing(String);

impl FromStr for Thing {
    type Err = Failure;

    fn from_str(text: &str) -> Result<Self, Failure> {
        let named = text.split_once(':').is_some_and(|(kind, id)| {
            matches!(kind, "app" | "folder" | "machine")
                && (1..=64).contains(&id.len())
                && id
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        });
        if named || text == "server" {
            Ok(Self(text.to_owned()))
        } else {
            Err(Failure::refused(
                "The name of the thing to copy is not valid.",
            ))
        }
    }
}

impl Thing {
    /// The identifier, when this is a shared folder.
    #[must_use]
    pub fn folder(&self) -> Option<&str> {
        self.0.strip_prefix("folder:")
    }
}

/// The full identifier of a stored copy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct CopyId(String);

impl FromStr for CopyId {
    type Err = Failure;

    fn from_str(text: &str) -> Result<Self, Failure> {
        let full = text.len() == 64
            && text
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
        if full {
            Ok(Self(text.to_owned()))
        } else {
            Err(Failure::refused("The identifier of the copy is not valid."))
        }
    }
}

macro_rules! text_form {
    ($name:ident) => {
        impl TryFrom<String> for $name {
            type Error = Failure;

            fn try_from(text: String) -> Result<Self, Failure> {
                text.parse()
            }
        }

        impl From<$name> for String {
            fn from(name: $name) -> Self {
                name.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str(&self.0)
            }
        }
    };
}

text_form!(Thing);
text_form!(CopyId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_closed_names_are_accepted() {
        for good in ["server", "app:jellyfin", "folder:0194-aa", "machine:ha"] {
            assert!(good.parse::<Thing>().is_ok(), "{good}");
        }
        for bad in [
            "", "app:", "app:a,b", "app:A", "disk:a", "app:../x", "--host",
        ] {
            assert!(bad.parse::<Thing>().is_err(), "{bad}");
        }
        assert!("ab".repeat(32).parse::<CopyId>().is_ok());
        for bad in ["latest", "abcdef12", "--no-lock"] {
            assert!(bad.parse::<CopyId>().is_err(), "{bad}");
        }
    }
}
