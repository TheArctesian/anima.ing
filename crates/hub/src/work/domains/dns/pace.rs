//! How often programs may make the hub ask the provider. The provider counts the requests of the
//! token for everybody, so without a limit a program could use up those of the person. Pure.

use chrono::{DateTime, TimeDelta, Utc};

/// For all programs together. Cloudflare takes 1200 requests in 5 minutes.
const MOST: u32 = 60;
const WINDOW: TimeDelta = TimeDelta::minutes(1);

#[derive(Default)]
pub(super) struct Pace(Option<(DateTime<Utc>, u32)>);

impl Pace {
    /// Counts one read at `now`; false when it is one too many.
    pub(super) fn takes(&mut self, now: DateTime<Utc>) -> bool {
        let (start, count) = match self.0 {
            Some((start, count)) if now - start < WINDOW => (start, count),
            _ => (now, 0),
        };
        self.0 = Some((start, (count + 1).min(MOST + 1)));
        count < MOST
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_waits_for_the_next_minute_after_sixty_reads() {
        let at = DateTime::<Utc>::UNIX_EPOCH;
        let mut pace = Pace::default();
        assert!((0..60).all(|_| pace.takes(at)));
        assert!(!pace.takes(at + TimeDelta::seconds(59)));
        assert!(pace.takes(at + TimeDelta::seconds(60)));
    }
}
