//! The header `Anima-Signature` of a request of the daemon (K10 Sections 15.5 and 15.6).

use std::sync::Mutex;

use chrono::{DateTime, TimeDelta, Timelike as _, Utc};
use daemon_core::device_key::{Header, NONCE_BYTES, Request, Subject};
use uuid::Uuid;

use super::{DeviceKey, KeyError};

/// The clock of the daemon, corrected by the `Date` header of the last answer of the hub, so a
/// machine whose clock is wrong still signs a time that the hub takes (K10 Section 15.6).
pub struct Clock {
    skew: Mutex<TimeDelta>,
}

/// The one clock of the process.
pub static CLOCK: Clock = Clock::new();

impl Clock {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            skew: Mutex::new(TimeDelta::zero()),
        }
    }

    #[must_use]
    pub fn now(&self) -> DateTime<Utc> {
        Utc::now()
            + *self
                .skew
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Takes the `Date` header of an answer of the hub (RFC 9110: 1 second resolution). A
    /// header that does not read changes nothing.
    pub fn observe(&self, date: &str, received: DateTime<Utc>) {
        let Ok(hub) = DateTime::parse_from_rfc2822(date) else {
            return;
        };
        let skew = hub.with_timezone(&Utc) - received;
        // Under 2 seconds is the resolution of the header, not a wrong clock.
        let skew = if skew.num_seconds().abs() < 2 {
            TimeDelta::zero()
        } else {
            skew
        };
        *self
            .skew
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = skew;
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}

/// The value of the header for one request: a new nonce each time, also for a request that is
/// sent again.
///
/// # Errors
/// [`KeyError`] when no random bytes or no signature can be had.
pub fn sign_request(
    key: &DeviceKey,
    hub: Uuid,
    device: Uuid,
    (method, path): (&str, &str),
    subject: Subject<'_>,
    time: DateTime<Utc>,
) -> Result<String, KeyError> {
    let mut nonce = [0; NONCE_BYTES];
    getrandom::fill(&mut nonce).map_err(|_| KeyError::Random)?;
    let time = time.with_nanosecond(0).unwrap_or(time);
    let nonce_text = Header::nonce_text(nonce);
    let text = Request {
        hub,
        method,
        path,
        device,
        time,
        nonce: &nonce_text,
        subject,
    }
    .text();
    let signature = key.sign(&text)?;
    Ok(Header::new(key.public().id(), time, nonce, signature).render())
}
