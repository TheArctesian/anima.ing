//! One request, as a person or a program of the server sends it.
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    Error, Result,
    network::Home,
    people::{Grant, password::Password},
};

/// The most bytes of one request.
pub const MAX_REQUEST: u64 = 64 << 10;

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
}

/// # Errors
/// The bytes are not one request. The error never holds a part of them, because a password can be
/// among them.
pub fn parse(bytes: &[u8]) -> Result<Request> {
    serde_json::from_slice(bytes).map_err(|_| Error::BadRequest("The request is not valid."))
}
