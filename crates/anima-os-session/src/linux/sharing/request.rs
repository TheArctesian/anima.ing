//! What the page may ask about the people and the home network, and the same as the sharing program
//! reads it.
use crate::linux::owner::{Agreed, checked, secret::Password, typed};
use serde::{Deserialize, Deserializer, Serialize};
use uuid::Uuid;

/// The program allows 128 characters, and one has at most 4 bytes.
const MOST_PASSWORD: usize = 512;
const MOST_NETWORK: usize = 64;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
enum Right {
    Read,
    Write,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Grant {
    id: Uuid,
    right: Right,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct AddPerson {
    #[serde(deserialize_with = "typed")]
    name: String,
    password: Password<MOST_PASSWORD>,
    folders: Vec<Grant>,
    /// The same request again gives the same person.
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SetPassword {
    #[serde(rename(deserialize = "person"))]
    id: Uuid,
    password: Password<MOST_PASSWORD>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SetFolders {
    #[serde(rename(deserialize = "person"))]
    id: Uuid,
    /// All folders of the person, and not only what changes.
    folders: Vec<Grant>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RemovePerson {
    #[serde(rename(deserialize = "person"))]
    id: Uuid,
    #[serde(deserialize_with = "typed")]
    confirm: String,
    #[serde(rename = "confirmed", skip_serializing)]
    _agreed: Agreed,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Network {
    #[serde(deserialize_with = "word")]
    interface: String,
    #[serde(deserialize_with = "word")]
    router: String,
}

fn word<'de, D: Deserializer<'de>>(from: D) -> std::result::Result<String, D::Error> {
    checked(from, |text| {
        (1..=MOST_NETWORK).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_graphic())
    })
}

/// The home network always has a value here. No network at all is the next request.
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct SetNetwork {
    network: Network,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<Uuid>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ClearNetwork {
    #[serde(rename = "confirmed", skip_serializing)]
    _agreed: Agreed,
    #[serde(skip_deserializing)]
    network: Option<Network>,
}
