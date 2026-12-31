//! The control socket's wire form (`link/control/control.go`): one JSON line out, one in.
//! A parse error never carries the line's text: serde quotes values, and one can be an invite (LOG-007).

use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

use super::{Error, Refusal};

/// The longest request or reply line, without its newline (`maxLine` of the link).
pub(super) const MAX_LINE: usize = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Request<'a> {
    DevicesList,
    ExitOpen {
        target: &'a str,
        caller: &'a str,
    },
    AndroidApps {
        key: &'a str,
        action: &'a str,
        job: Option<&'a Value>,
    },
    DevicesRevoke {
        key: &'a str,
    },
    InvitesMake {
        name: &'a str,
        /// A shorter life than the 15 minutes that the link gives an invite (LNK-003).
        minutes: Option<u32>,
    },
    InvitesList,
    InvitesCancel {
        id: &'a str,
    },
    RelayShow,
    AddressShow,
}

impl Request<'_> {
    /// A verb with no arguments sends none: the link refuses an argument field it does not know.
    pub fn line(self) -> Vec<u8> {
        let request: Value = match self {
            Self::ExitOpen { target, caller } => {
                json!({"verb":"exit.open","args":{"target":target,"caller":caller}})
            }
            Self::AndroidApps { key, action, job } => {
                let mut args = json!({"key":key,"action":action});
                if let Some(job) = job {
                    args["job"] = job.clone();
                }
                json!({"verb":"android.apps","args":args})
            }
            Self::DevicesList => json!({ "verb": "devices.list" }),
            Self::DevicesRevoke { key } => {
                json!({ "verb": "devices.revoke", "args": { "key": key } })
            }
            Self::InvitesMake { name, minutes } => {
                let mut args = json!({ "name": name });
                if let Some(minutes) = minutes {
                    args["minutes"] = minutes.into();
                }
                json!({ "verb": "invites.make", "args": args })
            }
            Self::InvitesList => json!({ "verb": "invites.list" }),
            Self::InvitesCancel { id } => {
                json!({ "verb": "invites.cancel", "args": { "id": id } })
            }
            Self::RelayShow => json!({ "verb": "relay.show" }),
            Self::AddressShow => json!({ "verb": "address.show" }),
        };
        let mut line = request.to_string().into_bytes();
        line.push(b'\n');
        line
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reply<T> {
    ok: bool,
    #[serde(default = "none")]
    result: Option<T>,
    #[serde(default)]
    error: Option<Refused>,
}

/// `Option::None` without a `T: Default` bound.
const fn none<T>() -> Option<T> {
    None
}

/// The message is not read: the hub says the refusal in its own words.
#[derive(Deserialize)]
struct Refused {
    code: String,
}

pub(super) fn parse_reply<T: DeserializeOwned>(line: &[u8]) -> Result<T, Error> {
    let reply: Reply<T> = serde_json::from_slice(line).map_err(|_| Error::Unreadable)?;
    match (reply.ok, reply.result, reply.error) {
        (true, Some(value), None) => Ok(value),
        // A verb with no answer (`invites.cancel`) replies `"result":null`.
        (true, None, None) => serde_json::from_value(Value::Null).map_err(|_| Error::Unreadable),
        (false, None, Some(refused)) => Err(Error::Refused(Refusal::of_code(&refused.code))),
        _ => Err(Error::Unreadable),
    }
}
