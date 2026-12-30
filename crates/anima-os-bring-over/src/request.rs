//! What the console sends on the standard input.
use std::{fmt, io::Read};

use serde::{Deserialize, Deserializer, de::DeserializeOwned};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{Error, Result, path::Pick};

const INPUT_BYTES: u64 = 1 << 20;
const LOGIN_BYTES: usize = 256;

/// It has no `Display` and no `Serialize`, `Debug` hides it, and it leaves the memory at the end.
#[derive(Clone)]
pub struct Password(Zeroizing<String>);

impl Password {
    #[must_use]
    pub fn new(text: String) -> Self {
        Self(Zeroizing::new(text))
    }

    pub(crate) fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Password(hidden)")
    }
}

impl<'de> Deserialize<'de> for Password {
    fn deserialize<D: Deserializer<'de>>(input: D) -> std::result::Result<Self, D::Error> {
        String::deserialize(input).map(Self::new)
    }
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", deny_unknown_fields)]
pub enum Source {
    Drive {
        id: String,
    },
    Server {
        address: String,
        name: Option<String>,
        password: Option<Password>,
    },
}

impl Source {
    /// # Errors
    /// A text cannot be a name or a password.
    pub fn require_plain(&self) -> Result<()> {
        let Self::Server { name, password, .. } = self else {
            return Ok(());
        };
        let plain = |text: &str| text.len() <= LOGIN_BYTES && !text.chars().any(char::is_control);
        let password = password.as_ref().map(Password::expose);
        if name.as_deref().is_none_or(plain) && password.is_none_or(plain) {
            Ok(())
        } else {
            Err(Error::BadRequest("The name or the password is not valid."))
        }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Probe {
    pub address: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Browse {
    pub source: Source,
    pub path: String,
    /// The `next` of the answer before, for the names after it.
    pub after: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Start {
    pub request_id: Uuid,
    pub source: Source,
    pub items: Vec<Pick>,
    pub folder: Uuid,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Named {
    pub job: Uuid,
}

/// # Errors
/// The input is too long or is not the expected object. The error never repeats a part of it.
pub fn read<T: DeserializeOwned>(input: impl Read) -> Result<T> {
    const INVALID: Error = Error::BadRequest("The request is not valid.");
    // Room for all of it, so that no smaller buffer with a password in it is given back.
    let room = usize::try_from(INPUT_BYTES + 1).map_err(|_| INVALID)?;
    let mut bytes = Zeroizing::new(Vec::with_capacity(room));
    let read = input.take(INPUT_BYTES + 1).read_to_end(&mut bytes);
    if read.map_err(|_| INVALID)? as u64 > INPUT_BYTES {
        return Err(INVALID);
    }
    serde_json::from_slice(&bytes).map_err(|error| {
        // Serde drops the type of our own error, and a path has its own code.
        if error.to_string().starts_with("This path") {
            Error::BadPath("This path cannot be used.")
        } else {
            INVALID
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOLDER: &str = "0199a0b1-1111-7aaa-8bbb-000000000001";

    #[test]
    fn a_request_is_read_and_its_password_is_never_shown() {
        let text = format!(
            r#"{{"requestId":"{FOLDER}","folder":"{FOLDER}","items":[{{"path":"Photos","skip":["Photos/raw"]}}],
            "source":{{"kind":"server","address":"nas.local","name":"ann","password":"PLANTED"}}}}"#
        );
        let start: Start = read(text.as_bytes()).unwrap();
        assert_eq!(start.items[0].skip[0].as_str(), "Photos/raw");
        assert!(!format!("{start:?}").contains("PLANTED"));
        start.source.require_plain().unwrap();
    }

    #[test]
    fn a_wrong_request_is_refused_without_its_text() {
        let wrong = |text: &str| read::<Named>(text.as_bytes()).unwrap_err();
        for text in ["", "{}", r#"{"job":"PLANTED"}"#, r#"{"job":null,"x":1}"#] {
            assert_eq!(wrong(text).code(), "bad_request");
            assert!(!wrong(text).to_string().contains("PLANTED"));
        }
        let long = " ".repeat(2 << 20);
        assert_eq!(wrong(&long).code(), "bad_request");
        let path = r#"{"path":"../etc"}"#;
        assert_eq!(
            read::<Pick>(path.as_bytes()).unwrap_err().code(),
            "bad_path"
        );
    }

    #[test]
    fn a_line_break_cannot_add_a_line_to_the_file_for_another_program() {
        let source = Source::Server {
            address: "10.0.0.2".into(),
            name: Some("ann".into()),
            password: Some(Password::new("a\nusername = root".into())),
        };
        assert_eq!(source.require_plain().unwrap_err().code(), "bad_request");
    }
}
