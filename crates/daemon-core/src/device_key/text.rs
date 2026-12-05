//! The texts that a device key signs: a request (K10 Section 15.5) and the proof that a daemon
//! holds the private part of a key that it offers (K8 Section 12). The parts of a text are
//! joined with a line feed, in UTF-8.

use chrono::{DateTime, SecondsFormat, Utc};
use sha2::{Digest as _, Sha256};
use uuid::Uuid;

/// The first line of the text of a signed request.
const REQUEST: &str = "anima-work-signature-v1";

/// What the last line of a signed request covers.
#[derive(Clone, Copy)]
pub enum Subject<'a> {
    /// The exact bytes of the body: the line is their SHA-256 as 64 lower-case hex characters.
    Body(&'a [u8]),
    /// The values of the headers `Anima-Artifact-Job`, `-Attempt`, `-Bytes`, `-Archive` and
    /// `-Manifest` of `POST /work/v1/artifact`, in that order, joined with a space: the hub
    /// checks the signature before it reads the streamed body.
    Artifact([&'a str; 5]),
}

/// One request of a daemon to its hub, as its signature covers it.
#[derive(Clone, Copy)]
pub struct Request<'a> {
    /// The identity of the hub (`Enrolled.hub`), so a request for one hub is not valid at another.
    pub hub: Uuid,
    pub method: &'a str,
    /// The path, with no query.
    pub path: &'a str,
    pub device: Uuid,
    pub time: DateTime<Utc>,
    /// The nonce as the header spells it.
    pub nonce: &'a str,
    pub subject: Subject<'a>,
}

impl Request<'_> {
    /// The seven lines that the key signs.
    #[must_use]
    pub fn text(&self) -> Vec<u8> {
        let last = match self.subject {
            Subject::Body(body) => hex(&Sha256::digest(body)),
            Subject::Artifact(values) => values.join(" "),
        };
        let lines = [
            REQUEST.to_owned(),
            self.hub.hyphenated().to_string(),
            format!("{} {}", self.method, self.path),
            self.device.hyphenated().to_string(),
            self.time.to_rfc3339_opts(SecondsFormat::Secs, true),
            self.nonce.to_owned(),
            last,
        ];
        lines.join("\n").into_bytes()
    }
}

/// The proof that the daemon holds the private part of the key that it offers (K8 Section 12).
#[derive(Clone, Copy)]
pub enum Proof<'a> {
    /// At the enrolment: bound to the enrolment code, which the hub then uses up.
    Enrol { code: &'a str },
    /// A key sent to `POST /daemon/v1/device-key`.
    Add { device: Uuid, hub: Uuid },
    /// The new key of a renewal.
    Renew { device: Uuid, hub: Uuid },
}

impl Proof<'_> {
    #[must_use]
    pub fn text(&self) -> Vec<u8> {
        let lines = match *self {
            Self::Enrol { code } => vec!["anima-device-key-v1 enrol".to_owned(), code.to_owned()],
            Self::Add { device, hub } => bound("anima-device-key-v1 add", device, hub),
            Self::Renew { device, hub } => bound("anima-device-key-v1 renew", device, hub),
        };
        lines.join("\n").into_bytes()
    }
}

fn bound(first: &str, device: Uuid, hub: Uuid) -> Vec<String> {
    vec![
        first.to_owned(),
        device.hyphenated().to_string(),
        hub.hyphenated().to_string(),
    ]
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, byte| {
            let _ = write!(out, "{byte:02x}");
            out
        })
}
