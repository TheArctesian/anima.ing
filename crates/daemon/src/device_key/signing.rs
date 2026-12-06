//! The header `Anima-Signature` of a request of the daemon (K10 Sections 15.5 and 15.6).

use std::sync::{Arc, Mutex, RwLock};

use chrono::{DateTime, TimeDelta, Timelike as _, Utc};
use daemon_core::device_key::{Header, NONCE_BYTES, Request, Subject};
use uuid::Uuid;

use super::{DeviceKey, KeyError};

/// The clock of the daemon, corrected by the `Date` header of the last answer of the hub, so a
/// machine whose clock is wrong still signs a time that the hub takes (K10 Section 15.6).
pub struct Clock {
    skew: Mutex<TimeDelta>,
}

/// The largest correction the daemon takes. A `Date` further off is ignored: a machine clock
/// wrong by more than this needs fixing at the machine, and an answer shaped on the way cannot
/// move the signed time further, which bounds a replay of a captured request into the future.
pub const MAX_SKEW: TimeDelta = TimeDelta::hours(1);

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
    /// header that does not read, or that is more than [`MAX_SKEW`] off, changes nothing.
    pub fn observe(&self, date: &str, received: DateTime<Utc>) {
        let Ok(hub) = DateTime::parse_from_rfc2822(date) else {
            return;
        };
        let skew = hub.with_timezone(&Utc) - received;
        if skew.abs() > MAX_SKEW {
            return;
        }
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
    (hub, device): (Uuid, Uuid),
    (method, path, subject): (&str, &str, Subject<'_>),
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

/// The key that signs the requests of this process to the hub, with the identities that the
/// signed text names (K10 Section 15.5).
pub struct Signing {
    key: DeviceKey,
    hub: Uuid,
    device: Uuid,
}

impl Signing {
    #[must_use]
    pub const fn new(key: DeviceKey, hub: Uuid, device: Uuid) -> Self {
        Self { key, hub, device }
    }

    /// The value of the header of `POST path` with `subject`, at `time`.
    ///
    /// # Errors
    /// As [`sign_request`].
    pub fn header(
        &self,
        path: &str,
        subject: Subject<'_>,
        time: DateTime<Utc>,
    ) -> Result<String, KeyError> {
        self.header_for(("POST", path), subject, time)
    }

    /// As [`Self::header`], for a request of `method`: the `GET` of a checkpoint signs an empty
    /// body (R-NEW-w7code).
    ///
    /// # Errors
    /// As [`sign_request`].
    pub fn header_for(
        &self,
        (method, path): (&str, &str),
        subject: Subject<'_>,
        time: DateTime<Utc>,
    ) -> Result<String, KeyError> {
        sign_request(
            &self.key,
            (self.hub, self.device),
            (method, path, subject),
            time,
        )
    }
}

/// The signing key of the process: none before the daemon has a key and knows its hub. A
/// rotation replaces it when the next token is saved.
pub struct Signer {
    current: RwLock<Option<Arc<Signing>>>,
}

/// The one signer of the process, read by each client of the hub.
pub static SIGNER: Signer = Signer::new();

impl Signer {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            current: RwLock::new(None),
        }
    }

    #[must_use]
    pub fn current(&self) -> Option<Arc<Signing>> {
        self.current
            .read()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    pub fn set(&self, signing: Option<Signing>) {
        *self
            .current
            .write()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = signing.map(Arc::new);
    }
}

impl Default for Signer {
    fn default() -> Self {
        Self::new()
    }
}
