//! Tunnel tickets (K4 §1, API-009): 32 random bytes shown once as base64url; only their
//! SHA-256 is kept, in memory (LOG-007).

use std::{fmt, time::Duration};

use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use chrono::{DateTime, TimeDelta, Utc};
use sha2::{Digest as _, Sha256};
use zeroize::Zeroizing;

use super::{Command, Woken, model::Protocol};
use crate::{
    fleet::events::{ClientAddr, Operator},
    ids::{DeviceId, SessionId},
};

pub(super) const TOKEN_BYTES: usize = 32;

/// 32 bytes in unpadded base64url.
const TOKEN_CHARS: usize = 43;

/// A ticket is redeemable this long after it is issued (K4 §1).
pub(super) const LIFETIME: TimeDelta = TimeDelta::seconds(30);

/// In place of the usual 8 seconds: a device that was asleep needs time to boot (K4 Section 1).
pub(super) const WOKEN_OPENING: Duration = Duration::from_secs(120);

pub(super) const RECONNECT: Duration = Duration::from_secs(2);

/// The files tunnel's path (K4 Section 1 `tunnelPath`, Section 9).
pub(super) const FILES_PATH: &str = "/files";

/// No `Debug`, `Display`, `Clone` or `Serialize`, so it cannot reach a log or an error (LOG-007).
pub(super) struct TicketToken(Zeroizing<String>);

impl TicketToken {
    pub(super) fn from_random(mut bytes: [u8; TOKEN_BYTES]) -> Self {
        let text = Zeroizing::new(URL_SAFE_NO_PAD.encode(bytes));
        zeroize::Zeroize::zeroize(&mut bytes);
        Self(text)
    }

    pub(super) fn expose(&self) -> &str {
        &self.0
    }

    pub(super) fn hash(&self) -> TicketHash {
        hash_of(self.expose()).expect("a ticket token encodes 32 bytes")
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct TicketHash([u8; 32]);

/// Only canonical unpadded base64url is accepted, so each token has one spelling.
pub(super) fn hash_of(presented: &str) -> Option<TicketHash> {
    if presented.len() != TOKEN_CHARS {
        return None;
    }
    let bytes = Zeroizing::new(URL_SAFE_NO_PAD.decode(presented).ok()?);
    if bytes.len() != TOKEN_BYTES {
        return None;
    }
    Some(TicketHash(Sha256::digest(&*bytes).into()))
}

pub struct Ticket {
    pub session: SessionId,
    pub protocol: Protocol,
    token: TicketToken,
    pub expires_at: DateTime<Utc>,
    /// The protocol's, or [`FILES_PATH`] for a files ticket (K4 Section 1 `tunnelPath`).
    pub tunnel_path: &'static str,
    /// `startSession` sent a Wake-on-LAN packet first (K4 Section 1 `wakeSent`).
    pub wake_sent: bool,
    /// How the packet left, or why none did (K1 `wake` and `wakeNotSent`; TRL-004).
    pub woken: Woken,
}

impl Ticket {
    pub(super) const fn new(
        session: SessionId,
        protocol: Protocol,
        token: TicketToken,
        expires_at: DateTime<Utc>,
    ) -> Self {
        Self {
            session,
            protocol,
            token,
            expires_at,
            tunnel_path: protocol.tunnel_path(),
            wake_sent: false,
            woken: Woken::NotAsked,
        }
    }

    pub(super) const fn files(
        session: SessionId,
        token: TicketToken,
        expires_at: DateTime<Utc>,
    ) -> Self {
        Self {
            session,
            protocol: Protocol::Ssh,
            token,
            expires_at,
            tunnel_path: FILES_PATH,
            wake_sent: false,
            woken: Woken::NotAsked,
        }
    }

    /// The token text, for the `startSession` response only.
    #[must_use]
    pub fn token(&self) -> &str {
        self.token.expose()
    }
}

impl fmt::Debug for Ticket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Ticket")
            .field("session", &self.session)
            .field("protocol", &self.protocol)
            .field("token", &"[redacted]")
            .field("expires_at", &self.expires_at)
            .field("tunnel_path", &self.tunnel_path)
            .field("wake_sent", &self.wake_sent)
            .field("woken", &self.woken)
            .finish()
    }
}

/// The display values are as the client sent them, already within bounds (GW-012).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PendingTicket {
    pub operator: Operator,
    pub session: SessionId,
    pub client: ClientAddr,
    pub device: DeviceId,
    pub protocol: Protocol,
    pub display: guac_protocol::Display,
    /// As the client sent it; the tunnel checks its shape before guacd sees it.
    pub timezone: Option<String>,
    pub expires_at: DateTime<Utc>,
    pub wake_sent: bool,
    pub view_only: bool,
    /// What the SSH session runs in place of a shell (K4 Section 8.8).
    pub command: Option<Command>,
    pub picture: AskedPicture,
}

/// How the tunnel request asked to get the picture (K4 Section 2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AskedPicture {
    #[default]
    Images,
    /// The client decodes H.264 (DRS-004).
    Video,
    /// The device's own VNC stream (RA-084).
    DeviceStream,
}

impl PendingTicket {
    pub(super) fn is_expired(&self, now: DateTime<Utc>) -> bool {
        now >= self.expires_at
    }

    pub(super) fn admits(&self, presented: &Presented<'_>, now: DateTime<Utc>) -> bool {
        !self.is_expired(now)
            && self.client == presented.client
            && (presented.tunnel_path)(self.protocol) == presented.path
    }
}

/// Holds the token borrowed, never copied.
#[derive(Clone, Copy)]
pub struct Presented<'a> {
    pub token: &'a str,
    pub client: ClientAddr,
    pub path: &'a str,
    /// Where a ticket for each protocol is opened: `Protocol::tunnel_path` in the hub.
    pub tunnel_path: fn(Protocol) -> &'static str,
}

impl<'a> Presented<'a> {
    /// `token` from `client` on `/terminal`, as the app opens an SSH session (K4 Section 8.1).
    #[must_use]
    pub fn terminal(token: &'a str, client: ClientAddr) -> Self {
        Self {
            token,
            client,
            path: Protocol::Ssh.tunnel_path(),
            tunnel_path: Protocol::tunnel_path,
        }
    }
}
