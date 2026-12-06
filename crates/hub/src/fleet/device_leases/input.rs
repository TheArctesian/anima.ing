//! Lease-bound observation freshness and once-only input admission (THR-221).

use chrono::{DateTime, TimeDelta, Utc};
use uuid::Uuid;

use super::{Caller, Error, LeaseScope};
use crate::ids::{OperatorId, TokenId};

mod records;
pub use records::{admit_in, complete_in, reap};

const FRAME_AGE: TimeDelta = TimeDelta::seconds(2);
const OBSERVATION_AGE: TimeDelta = TimeDelta::seconds(30);
const RECEIPT_AGE: TimeDelta = TimeDelta::minutes(5);

/// The latest received display and the observation kept by the access listener. These times
/// are measured at the hub. A rotation or display resize supplies a new display identifier.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentObservation {
    pub current_display: Uuid,
    pub observation: Observation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Observation {
    pub scope: LeaseScope,
    pub id: Uuid,
    pub display: Uuid,
    pub observed_at: DateTime<Utc>,
    pub frame_at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Request {
    pub id: Uuid,
    pub observation: Uuid,
    /// Canonical digest of the typed operation and its observation, supplied by the listener.
    pub fingerprint: [u8; 32],
}

#[derive(Clone, Copy, Debug)]
pub struct Check<'a> {
    pub caller: &'a Caller,
    pub scope: LeaseScope,
    pub request: Request,
    pub current: Option<CurrentObservation>,
    pub now: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResultState {
    Pending,
    Sent,
    PossiblySent,
    NotSent,
}

impl ResultState {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Sent => "sent",
            Self::PossiblySent => "possibly_sent",
            Self::NotSent => "not_sent",
        }
    }

    fn parse(value: &str) -> Option<Self> {
        [Self::Pending, Self::Sent, Self::PossiblySent, Self::NotSent]
            .into_iter()
            .find(|state| state.as_str() == value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Admission {
    Dispatch(Attempt),
    Existing(ResultState),
}

/// Only a committed `Dispatch` may issue a device action. The attempt can be carried to the
/// result writer after a single delivery. It contains neither input text nor device credentials.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attempt {
    key: Key,
    fingerprint: [u8; 32],
    expires_at: DateTime<Utc>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Key {
    account: OperatorId,
    token: TokenId,
    scope: LeaseScope,
    operation: Uuid,
}

impl Check<'_> {
    fn key(self) -> Key {
        Key {
            account: self.caller.holder().account,
            token: self.caller.holder().token,
            scope: self.scope,
            operation: self.request.id,
        }
    }

    fn current(self) -> Result<(), Error> {
        let current = self.current.ok_or(Error::Conflict)?;
        let observed = current.observation;
        let observation_age = self.now - observed.observed_at;
        let frame_age = self.now - observed.frame_at;
        if observed.scope != self.scope
            || observed.id != self.request.observation
            || observed.display != current.current_display
            || observation_age < TimeDelta::zero()
            || observation_age >= OBSERVATION_AGE
            || frame_age < TimeDelta::zero()
            || frame_age > FRAME_AGE
        {
            return Err(Error::Conflict);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
