//! What one RDP or VNC session may move between the operator's computer and the device, fixed for the
//! session's life (K4 Section 4, RA-021, RA-033, GW-015). The hub reads it from the device record.

use serde::{Deserialize, Serialize};

/// The credential names guacd's RDP plugin asks for with `required` (GW-015).
const RDP_PROMPTS: &[&str] = &["username", "password", "domain"];
/// The credential names guacd's VNC plugin asks for with `required` (GW-015).
const VNC_PROMPTS: &[&str] = &["username", "password"];

/// A desktop protocol: what the Guacamole tunnel serves (K4 Section 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Desktop {
    Rdp,
    Vnc,
}

impl Desktop {
    /// The name the handshake's `select` sends (K4 Section 3 step 1).
    #[must_use]
    pub const fn select(self) -> &'static str {
        match self {
            Self::Rdp => "rdp",
            Self::Vnc => "vnc",
        }
    }
}

/// What the client's request asks for (K4 Section 2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AskedPicture {
    /// Drawing instructions and pictures.
    #[default]
    Images,
    /// The same, with H.264 for large changes (DRS-004).
    Video,
    /// The Mac's own VNC stream (RA-084).
    DeviceStream,
}

/// Who decodes the device's picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Picture {
    /// The gateway, which sends drawing instructions.
    Drawn,
    /// The client, from a Mac's own VNC stream (RA-084).
    Passed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "each is a separate switch of the device (K4 Section 4)"
)]
pub struct Transfer {
    pub upload: bool,
    pub download: bool,
    pub copy: bool,
    pub paste: bool,
}

/// One session's switches. VNC has no audio input and no shared drive, so for VNC both are
/// always off, whatever the device's RDP settings say.
///
/// An unknown field does not read: a device must not run a session with a rule that it does not
/// know (K4 Section 15.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Policy {
    pub desktop: Desktop,
    pub view_only: bool,
    pub picture: Picture,
    pub transfer: Transfer,
    /// The client may send RDP audio input.
    pub microphone: bool,
    /// The RDP shared drive is mounted, so the client may browse it.
    pub shared_drive: bool,
}

impl Policy {
    /// A view-only session moves nothing, whatever the other switches say (RA-061). The relay applies
    /// this too, so the rule holds at each computer that relays a session.
    #[must_use]
    pub const fn settled(self) -> Self {
        if self.view_only {
            Self {
                transfer: Transfer {
                    upload: false,
                    download: false,
                    copy: false,
                    paste: false,
                },
                microphone: false,
                shared_drive: false,
                ..self
            }
        } else {
            self
        }
    }

    /// The same session for a client that decodes the picture itself; `None` when it may not. The
    /// device's clipboard is inside that stream, so it needs copying to be on (RA-033).
    #[must_use]
    pub const fn passing_through(self) -> Option<Self> {
        if matches!(self.desktop, Desktop::Vnc) && !self.view_only && self.transfer.copy {
            Some(Self {
                picture: Picture::Passed,
                ..self
            })
        } else {
            None
        }
    }

    pub(crate) const fn uploads(self) -> bool {
        self.shared_drive && self.transfer.upload
    }

    pub(crate) const fn downloads(self) -> bool {
        self.shared_drive && self.transfer.download
    }

    /// The credential names the client may answer once each after guacd's `required`. Any
    /// other name, such as `hostname`, `port` or a path, stays hub-only even if guacd asks
    /// (GW-013).
    pub(crate) const fn prompts(self) -> &'static [&'static str] {
        match self.desktop {
            Desktop::Rdp => RDP_PROMPTS,
            Desktop::Vnc => VNC_PROMPTS,
        }
    }
}
