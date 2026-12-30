//! What the page may ask. Each text is checked before it becomes an argument of a program.
use crate::linux::{Error, Result, session::plain};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use uuid::Uuid;
use zeroize::Zeroizing;

const MOST_NAME: usize = 64;
const MOST_ID: usize = 64;
const MOST_KEY: usize = 128;
const MOST_PATH: usize = 4_096;

/// The error never says what was wrong, because a text of the decoder can quote the request.
pub fn parsed<T: DeserializeOwned>(args: Value) -> Result<T> {
    serde_json::from_value(args).map_err(|_| INVALID)
}

pub fn empty(args: &Value) -> Result<()> {
    if args.as_object().is_some_and(serde_json::Map::is_empty) {
        Ok(())
    } else {
        Err(INVALID)
    }
}

const INVALID: Error = Error::Refused("Invalid backup request.");

/// Text that is accepted only when the function `$accepts` says so.
macro_rules! checked_text {
    ($name:ident, $accepts:ident) => {
        #[derive(Deserialize)]
        #[serde(try_from = "String")]
        pub struct $name(String);

        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = &'static str;

            fn try_from(text: String) -> std::result::Result<Self, Self::Error> {
                $accepts(&text).then_some(Self(text)).ok_or("invalid text")
            }
        }
    };
}

checked_text!(CopyId, is_copy);
checked_text!(Thing, is_thing);
checked_text!(FileSystem, is_file_system);
checked_text!(Name, is_name);
checked_text!(InCopy, is_in_copy);

/// The whole id of a stored copy; a short one could mean another copy later.
fn is_copy(text: &str) -> bool {
    let hexadecimal = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
    text.len() == 64 && text.bytes().all(hexadecimal)
}

fn is_thing(text: &str) -> bool {
    let allowed = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-';
    text == "server"
        || text.split_once(':').is_some_and(|(kind, id)| {
            ["app", "folder", "machine"].contains(&kind)
                && (1..=MOST_ID).contains(&id.len())
                && id.bytes().all(allowed)
        })
}

fn is_file_system(text: &str) -> bool {
    let allowed = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-';
    (1..=MOST_ID).contains(&text.len()) && text.bytes().all(allowed)
}

fn is_name(text: &str) -> bool {
    plain(text, MOST_NAME).as_deref() == Some(text)
}

/// A path inside a copy, from its top.
fn is_in_copy(text: &str) -> bool {
    text.starts_with('/')
        && text.len() <= MOST_PATH
        && !text.contains('\0')
        && !text.split('/').any(|part| part == ".." || part == ".")
}

/// The recovery key. It has no `Debug`, so no message can print it by mistake.
#[derive(Deserialize)]
#[serde(try_from = "String")]
pub struct Key(Zeroizing<String>);

impl TryFrom<String> for Key {
    type Error = &'static str;

    fn try_from(text: String) -> std::result::Result<Self, Self::Error> {
        let text = Zeroizing::new(text);
        let allowed = |byte: u8| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b' ';
        let accepted = (1..=MOST_KEY).contains(&text.len()) && text.bytes().all(allowed);
        accepted.then_some(Self(text)).ok_or("invalid key")
    }
}

impl Key {
    pub fn line(&self) -> Vec<u8> {
        [self.0.as_bytes(), b"\n"].concat()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OneThing {
    pub thing: Option<Thing>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Copies {
    pub thing: Option<Thing>,
    /// Only the newest copy of each thing.
    pub newest: Option<bool>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyPeople {
    pub copy: CopyId,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyPath {
    pub copy: CopyId,
    pub path: InCopy,
    pub first: Option<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Drive {
    file_system: FileSystem,
    name: Name,
}

impl Drive {
    pub fn input(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(&json!({
            "fileSystem":self.file_system.as_str(),
            "name":self.name.as_str(),
        }))?)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Adopt {
    file_system: FileSystem,
    name: Name,
    recovery_key: Key,
}

impl Adopt {
    pub fn input(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(&json!({
            "fileSystem":self.file_system.as_str(),
            "name":self.name.as_str(),
            "recoveryKey":self.recovery_key.0.as_str(),
        }))?)
    }
}

/// `confirmed` is there only for a change that the person agreed to.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OnePlace {
    place: Uuid,
    confirmed: Option<bool>,
}

impl OnePlace {
    pub fn unconfirmed(&self) -> Result<String> {
        match self.confirmed {
            None => Ok(self.place.to_string()),
            Some(_) => Err(INVALID),
        }
    }

    pub fn confirmed(&self) -> Result<String> {
        match self.confirmed {
            Some(true) => Ok(self.place.to_string()),
            _ => Err(INVALID),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct KeyOf {
    pub place: Uuid,
    pub recovery_key: Key,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Run {
    pub thing: Thing,
    pub place: Uuid,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CopyThing {
    pub copy: CopyId,
    pub thing: Thing,
    pub path: Option<InCopy>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OneJob {
    pub job: Uuid,
}
