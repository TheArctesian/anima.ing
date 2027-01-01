//! How often programs may make the hub ask the provider. The provider counts the requests of the
//! token for everybody, so without a limit a program could use up those of the person.

use std::sync::{Arc, Mutex, PoisonError};

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, Utc};

use crate::{
    clock::Clock,
    fleet::cloud_servers::providers::{Answer, Call, Caller, Unreachable},
};

/// Of all programs together: half of the 1200 requests that Cloudflare takes in 5 minutes.
const MOST: u32 = 120;
const WINDOW: TimeDelta = TimeDelta::minutes(1);
/// What a provider answers to too many requests.
const TOO_MANY: u16 = 429;

#[derive(Default)]
pub(super) struct Pace(Option<(DateTime<Utc>, u32)>);

impl Pace {
    /// Counts one request at `now`; false when it is one too many.
    fn takes(&mut self, now: DateTime<Utc>) -> bool {
        let (start, count) = match self.0 {
            Some((start, count)) if now - start < WINDOW => (start, count),
            _ => (now, 0),
        };
        self.0 = Some((start, (count + 1).min(MOST + 1)));
        count < MOST
    }
}

/// The caller of the programs. It answers a request that is one too many as the provider does,
/// and does not send it.
pub(super) struct Paced {
    pub caller: Arc<dyn Caller>,
    pub pace: Arc<Mutex<Pace>>,
    pub clock: Arc<dyn Clock>,
}

#[async_trait]
impl Caller for Paced {
    async fn send(&self, call: Call) -> Result<Answer, Unreachable> {
        let takes = (self.pace.lock())
            .unwrap_or_else(PoisonError::into_inner)
            .takes(self.clock.now());
        if takes {
            return self.caller.send(call).await;
        }
        Ok(Answer {
            status: TOO_MANY,
            body: Vec::new(),
        })
    }

    fn now(&self) -> DateTime<Utc> {
        self.caller.now()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_waits_for_the_next_minute_after_too_many_requests() {
        let at = DateTime::<Utc>::UNIX_EPOCH;
        let mut pace = Pace::default();
        assert!((0..120).all(|_| pace.takes(at)));
        assert!(!pace.takes(at + TimeDelta::seconds(59)));
        assert!(pace.takes(at + TimeDelta::seconds(60)));
    }
}
