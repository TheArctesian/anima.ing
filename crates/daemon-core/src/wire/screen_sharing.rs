//! Screen sharing on Linux between a daemon and its hub (K8 Section 11, LVS-005, R-NEW-lvs).
//! [`VncPassword`] is the one type that holds the password: it implements neither `Debug`,
//! `Display`, `Clone` nor `PartialEq`, and wipes on drop (LOG-007). It leaves only through
//! [`VncPassword::expose`] and the `password` member of [`VncReport`].

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};
use uuid::Uuid;
use zeroize::Zeroizing;

/// The longest password that VNC password sign-in uses (LVS-003).
pub const VNC_PASSWORD_CHARS: usize = 8;

/// The `screenSharing` member of the hub's `Accepted`: the open setup request of the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenSharingAsk {
    #[serde(rename = "setUp")]
    pub set_up: Uuid,
}

/// What the daemon did for a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VncOutcome {
    /// The daemon wrote the password into the server and restarted it.
    Set,
    /// The computer has no supported VNC server (LVS-002).
    NoServer,
    /// The daemon could not set the password.
    Failed,
}

/// `POST /daemon/v1/screen-sharing/vnc`. `request: None` with `Set` is a replacement that no
/// request asked for (LVS-006). `password` is present only with `Set`.
#[derive(Serialize, Deserialize)]
pub struct VncReport {
    pub device: Uuid,
    pub request: Option<Uuid>,
    pub outcome: VncOutcome,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        serialize_with = "write_password",
        deserialize_with = "read_password"
    )]
    pub password: Option<VncPassword>,
}

pub struct VncPassword(Zeroizing<String>);

impl VncPassword {
    /// `None` for an empty text, a text longer than [`VNC_PASSWORD_CHARS`], or one with a
    /// character that is not printable ASCII. Nothing of the text is kept on a failure.
    #[must_use]
    pub fn new(text: Zeroizing<String>) -> Option<Self> {
        let fits = (1..=VNC_PASSWORD_CHARS).contains(&text.len())
            && text.bytes().all(|byte| byte.is_ascii_graphic());
        fits.then_some(Self(text))
    }

    /// For the credential store or the server's configuration only; never logged (LOG-007).
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

#[expect(
    clippy::ref_option,
    reason = "serde's serialize_with passes the field by reference"
)]
fn write_password<S: Serializer>(
    password: &Option<VncPassword>,
    out: S,
) -> Result<S::Ok, S::Error> {
    match password {
        Some(password) => out.serialize_str(password.expose()),
        None => out.serialize_none(),
    }
}

/// The error never holds the text.
fn read_password<'de, D: Deserializer<'de>>(input: D) -> Result<Option<VncPassword>, D::Error> {
    let Some(text) = Option::<String>::deserialize(input)? else {
        return Ok(None);
    };
    VncPassword::new(Zeroizing::new(text))
        .map(Some)
        .ok_or_else(|| D::Error::custom("not a VNC password"))
}

/// The `screenSharing` member of `Accepted`: a member of the wrong shape is `None`, so it never
/// drops the rest of the answer, such as `keys` (K8 Section 11).
pub(super) fn read_ask<'de, D: Deserializer<'de>>(
    input: D,
) -> Result<Option<ScreenSharingAsk>, D::Error> {
    let member = serde_json::Value::deserialize(input)?;
    Ok(serde_json::from_value(member).ok())
}
