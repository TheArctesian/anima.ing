//! The pin decision (D-4) as a pure function, and the leaf fingerprint (D-5).

use std::fmt;

use sha2::{Digest, Sha256};

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Fingerprint([u8; 32]);

impl Fingerprint {
    pub fn of(der: &[u8]) -> Self {
        Self(Sha256::digest(der).into())
    }
}

/// 64 lower-case hex, the hub's form (H-4).
impl fmt::Display for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.iter().try_for_each(|byte| write!(f, "{byte:02x}"))
    }
}

impl fmt::Debug for Fingerprint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

#[derive(Clone, Debug)]
pub struct Pin {
    pub host: String,
    pub port: u16,
    pub sha256: Fingerprint,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    Default,
    Accept,
    Untrusted(Fingerprint),
    Mismatch {
        expected: Fingerprint,
        presented: Fingerprint,
    },
}

#[derive(Clone, Debug)]
pub struct Presented {
    pub host: String,
    pub port: u16,
    pub sha256: Fingerprint,
    pub system_trusted: bool,
}

/// A pin wins over system trust; any other host or port gets the system's handling.
pub fn decide(pin: Option<&Pin>, challenge: &Presented) -> Verdict {
    let presented = challenge.sha256;
    match pin {
        Some(pin)
            if pin.host.eq_ignore_ascii_case(&challenge.host) && pin.port == challenge.port =>
        {
            if pin.sha256 == presented {
                Verdict::Accept
            } else {
                Verdict::Mismatch {
                    expected: pin.sha256,
                    presented,
                }
            }
        }
        Some(_) => Verdict::Default,
        None if challenge.system_trusted => Verdict::Default,
        None => Verdict::Untrusted(presented),
    }
}
