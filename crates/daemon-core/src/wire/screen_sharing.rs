//! Screen sharing on Linux between a daemon and its hub (K8 Section 11, LVS-001 to LVS-006).
//! [`VncPassword`] is the one type that holds the password: it implements neither `Debug`,
//! `Display`, `Clone` nor `PartialEq`, and wipes on drop (LOG-007). It leaves only through
//! [`VncPassword::expose`], and through the `password` member of [`VncReport`].

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as _};
use uuid::Uuid;
use zeroize::Zeroizing;

/// The length of each password (LVS-003): the longest that VNC password sign-in uses.
pub const VNC_PASSWORD_CHARS: usize = 8;

/// The `screenSharing` member of the hub's `Accepted` answer: the open setup request.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenSharingAsk {
    #[serde(rename = "setUp", default, skip_serializing_if = "Option::is_none")]
    pub set_up: Option<Uuid>,
}

/// Reads the `screenSharing` member of `Accepted`; a member that does not read is `None`, so it
/// never makes the daemon lose the rest of the answer.
///
/// # Errors
/// Never: each failure is `None`.
pub fn lenient_ask<'de, D: Deserializer<'de>>(
    input: D,
) -> Result<Option<ScreenSharingAsk>, D::Error> {
    let raw = serde_json::Value::deserialize(input)?;
    Ok(serde_json::from_value(raw).ok())
}

/// What the daemon did with a request.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VncOutcome {
    /// The daemon set the password of krfb; the report holds it.
    Set,
    /// The computer has no krfb (LVS-002).
    NoServer,
    /// The daemon could not set the password.
    Failed,
}

/// `POST /daemon/v1/screen-sharing/vnc`. `request` is `None` for the replacement of LVS-006.
/// `password` is present only with [`VncOutcome::Set`].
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

impl VncReport {
    /// The report of a set password.
    #[must_use]
    pub const fn set(device: Uuid, request: Option<Uuid>, password: VncPassword) -> Self {
        Self {
            device,
            request,
            outcome: VncOutcome::Set,
            password: Some(password),
        }
    }

    /// The report of an outcome with no password.
    #[must_use]
    pub const fn without_password(
        device: Uuid,
        request: Option<Uuid>,
        outcome: VncOutcome,
    ) -> Self {
        Self {
            device,
            request,
            outcome,
            password: None,
        }
    }

    /// Whether the members agree: a password with `set`, and only with `set`.
    #[must_use]
    pub const fn is_whole(&self) -> bool {
        matches!(
            (self.outcome, &self.password),
            (VncOutcome::Set, Some(_)) | (VncOutcome::NoServer | VncOutcome::Failed, None)
        )
    }
}

/// A VNC password of [`VNC_PASSWORD_CHARS`] printable ASCII characters.
pub struct VncPassword(Zeroizing<String>);

impl VncPassword {
    /// `None` for text that is not [`VNC_PASSWORD_CHARS`] printable ASCII characters.
    #[must_use]
    pub fn new(text: Zeroizing<String>) -> Option<Self> {
        (text.len() == VNC_PASSWORD_CHARS && text.bytes().all(|byte| byte.is_ascii_graphic()))
            .then_some(Self(text))
    }

    /// For the VNC server's configuration and the hub's vault only; never logged (LOG-007).
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

#[expect(
    clippy::ref_option,
    reason = "serde's `serialize_with` passes the field by reference"
)]
fn write_password<S: Serializer>(value: &Option<VncPassword>, out: S) -> Result<S::Ok, S::Error> {
    match value {
        Some(password) => out.serialize_str(password.expose()),
        None => out.serialize_none(),
    }
}

/// The error never holds the text.
fn read_password<'de, D: Deserializer<'de>>(input: D) -> Result<Option<VncPassword>, D::Error> {
    let text = Zeroizing::new(String::deserialize(input)?);
    VncPassword::new(text)
        .map(Some)
        .ok_or_else(|| D::Error::custom("not a VNC password"))
}
