//! What the page may ask about files on a drive or an old server.
use crate::linux::{
    owner::{after, checked, path},
    session::plain,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};
use uuid::Uuid;
use zeroize::Zeroizing;

const MOST_ID: usize = 128;
/// The longest name in the domain name system.
const MOST_ADDRESS: usize = 253;
const MOST_NAME: usize = 256;
const MOST_PASSWORD: usize = 256;
const MOST_ITEMS: usize = 100;
const MOST_SKIPPED: usize = 1_000;

/// The password of an old server. It has no `Debug`, so no message can print it by mistake.
#[derive(Deserialize)]
#[serde(try_from = "String")]
struct Password(Zeroizing<String>);

impl TryFrom<String> for Password {
    type Error = &'static str;

    fn try_from(text: String) -> std::result::Result<Self, Self::Error> {
        let text = Zeroizing::new(text);
        let accepted = text.len() <= MOST_PASSWORD && !text.chars().any(char::is_control);
        accepted.then_some(Self(text)).ok_or("invalid password")
    }
}

impl Serialize for Password {
    fn serialize<S: Serializer>(&self, to: S) -> std::result::Result<S::Ok, S::Error> {
        to.serialize_str(&self.0)
    }
}

#[derive(Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Source {
    Drive {
        #[serde(deserialize_with = "drive")]
        id: String,
    },
    Server {
        #[serde(deserialize_with = "address")]
        address: String,
        #[serde(default, deserialize_with = "name")]
        name: Option<String>,
        password: Option<Password>,
    },
}

fn below<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<String, D::Error> {
    let path = path(from)?;
    if path.is_empty() {
        Err(D::Error::custom("invalid path"))
    } else {
        Ok(path)
    }
}

fn drive<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<String, D::Error> {
    checked(from, |text| {
        let allowed = |byte: u8| byte.is_ascii_alphanumeric() || b"-_.:".contains(&byte);
        (1..=MOST_ID).contains(&text.len()) && text.bytes().all(allowed)
    })
}

/// The program says whether it is on the home network.
fn address<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<String, D::Error> {
    checked(from, |text| {
        let allowed = |letter: char| letter.is_alphanumeric() || "-_.:[]%".contains(letter);
        (1..=MOST_ADDRESS).contains(&text.len())
            && !text.starts_with('-')
            && text.chars().all(allowed)
    })
}

fn name<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<Option<String>, D::Error> {
    let name = Option::<String>::deserialize(from)?;
    let accepted = |name: &str| name.is_empty() || plain(name, MOST_NAME).as_deref() == Some(name);
    if name.as_deref().is_none_or(accepted) {
        Ok(name)
    } else {
        Err(D::Error::custom("invalid name"))
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Probe {
    #[serde(deserialize_with = "address")]
    address: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Browse {
    source: Source,
    #[serde(deserialize_with = "path")]
    path: String,
    /// Where the page before this one ended.
    #[serde(
        default,
        deserialize_with = "after",
        skip_serializing_if = "Option::is_none"
    )]
    after: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct Asked {
    request_id: Uuid,
    source: Source,
    items: Vec<Pick>,
    folder: Uuid,
}

#[derive(Deserialize, Serialize)]
#[serde(try_from = "Asked", rename_all = "camelCase")]
pub struct Start {
    /// The same request again gives the same job.
    request_id: Uuid,
    source: Source,
    items: Vec<Pick>,
    folder: Uuid,
}

impl Start {
    /// More than the program takes in one job.
    pub fn too_many(&self) -> bool {
        let skipped: usize = self.items.iter().map(|pick| pick.skip.len()).sum();
        self.items.len() > MOST_ITEMS || skipped > MOST_SKIPPED
    }
}

/// The top of a drive is a choice, and the top of a server is only the list of its shares.
impl TryFrom<Asked> for Start {
    type Error = &'static str;

    fn try_from(asked: Asked) -> std::result::Result<Self, Self::Error> {
        let server = matches!(asked.source, Source::Server { .. });
        let top = asked.items.iter().any(|pick| pick.path.is_empty());
        if asked.items.is_empty() || server && top {
            return Err("invalid choice");
        }
        Ok(Self {
            request_id: asked.request_id,
            source: asked.source,
            items: asked.items,
            folder: asked.folder,
        })
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Pick {
    #[serde(deserialize_with = "path")]
    path: String,
    #[serde(default)]
    skip: Vec<Skipped>,
}

#[derive(Deserialize, Serialize)]
#[serde(transparent)]
struct Skipped(#[serde(deserialize_with = "below")] String);

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OneJob {
    job: Uuid,
}
