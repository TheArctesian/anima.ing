//! RDP and VNC passwords and their pure mapping to stored rows: one sealed row per kind
//! (SEC-003, DEV-011).

use crate::ids::DeviceId;

/// Which remote-desktop password a row holds; the `kind` column of `credentials.secrets`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PasswordKind {
    Rdp,
    Vnc,
}

impl PasswordKind {
    pub(super) const fn as_sql(self) -> &'static str {
        match self {
            Self::Rdp => "rdp_password",
            Self::Vnc => "vnc_password",
        }
    }
}

/// Who set a stored password (K1 `VncCredentialSource`; LVS-005).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EnteredBy {
    /// An operator typed it.
    Operator,
    /// The daemon of the device set it.
    Daemon,
}

impl EnteredBy {
    pub(super) const fn as_sql(self) -> &'static str {
        match self {
            Self::Operator => "operator",
            Self::Daemon => "daemon",
        }
    }

    pub(super) fn from_sql(text: &str) -> Option<Self> {
        [Self::Operator, Self::Daemon]
            .into_iter()
            .find(|by| by.as_sql() == text)
    }
}

/// The associated data that binds a sealed password to its device and kind, so a value moved
/// to another device or kind does not open:
/// `credentials.secrets:<device_id>:<kind>`, the device id as hyphenated lowercase UUID text.
/// Rows sealed since SEC-011 use the host-bound context of `host` instead; this one opens only
/// rows sealed before it.
pub(super) fn context(device: DeviceId, kind: PasswordKind) -> Vec<u8> {
    format!("credentials.secrets:{device}:{}", kind.as_sql()).into_bytes()
}
