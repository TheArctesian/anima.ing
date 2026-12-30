//! One request, as a person or a program of the server sends it.
use std::fmt;

use serde::{Deserialize, Deserializer};
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::{
    Error, Result,
    network::Home,
    people::{Grant, MAX_BYTES, password::Password},
};

/// The most bytes of one request. The largest record of an earlier server fits as text in JSON,
/// with the folders that came back.
pub const MAX_REQUEST: u64 = 2 * MAX_BYTES + (1 << 20);

/// The file with the people of an earlier server, as its backup holds it. Keys are in it. It is
/// text, so that only its own strict rules read it.
pub struct EarlierRecord(pub Zeroizing<String>);

impl<'de> Deserialize<'de> for EarlierRecord {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        String::deserialize(deserializer).map(|text| Self(Zeroizing::new(text)))
    }
}

impl fmt::Debug for EarlierRecord {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("EarlierRecord(hidden)")
    }
}

/// A folder of an earlier server, and the folder of this one that a restore made from it.
#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Origin {
    pub from: Uuid,
    pub to: Uuid,
}

#[derive(Debug, Deserialize)]
#[serde(
    tag = "action",
    rename_all = "kebab-case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
pub enum Request {
    // Empty braces, because serde accepts unknown fields beside a plain name.
    List {},
    /// A new password for the page to offer. Nothing keeps it.
    SuggestPassword {},
    /// The folder broker changed a folder. The answer comes when the shares follow it.
    Follow {},
    AddPerson {
        name: String,
        password: Password,
        folders: Vec<Grant>,
        request_id: Option<Uuid>,
    },
    SetPassword {
        id: Uuid,
        password: Password,
        request_id: Option<Uuid>,
    },
    /// The whole list. A folder that is not in it is closed for the person.
    SetFolders {
        id: Uuid,
        folders: Vec<Grant>,
        request_id: Option<Uuid>,
    },
    RemovePerson {
        id: Uuid,
        confirm: String,
        request_id: Option<Uuid>,
    },
    /// The home network, as `list` showed it, or none, which ends all sharing.
    SetNetwork {
        network: Option<Home>,
        request_id: Option<Uuid>,
    },
    /// Who would come with `restore-people`, and into which folders. It changes nothing.
    PreviewPeople {
        record: EarlierRecord,
        folders: Vec<Origin>,
    },
    /// The people of an earlier server, for a server that has none.
    RestorePeople {
        record: EarlierRecord,
        folders: Vec<Origin>,
        request_id: Option<Uuid>,
    },
}

/// # Errors
/// The bytes are not one request. The error never holds a part of them, because a password can be
/// among them.
pub fn parse(bytes: &[u8]) -> Result<Request> {
    serde_json::from_slice(bytes).map_err(|_| Error::BadRequest("The request is not valid."))
}
