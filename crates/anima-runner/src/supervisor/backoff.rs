//! The waits of the supervisor (K12 Section 4.4): the dial after a lost channel, and the orphan
//! time of the runs while no channel lives. Pure: each takes the time as a parameter.

use std::time::Duration;

use tokio::time::Instant;

/// The first wait after a lost channel.
pub const FIRST: Duration = Duration::from_secs(1);
/// The longest wait between two dials.
pub const LONGEST: Duration = Duration::from_secs(30);
/// The wait after a hub that failed its proof (K12 Section 4.2 step 5).
pub const DISTRUST: Duration = Duration::from_secs(5);
/// The time that a run lives with no channel before it stops as `orphan` (K10 Section 7).
pub const ORPHAN: Duration = Duration::from_secs(600);

/// The wait before the next dial: 1 second, then doubled up to 30 seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Backoff(Duration);

impl Default for Backoff {
    fn default() -> Self {
        Self(FIRST)
    }
}

impl Backoff {
    /// The wait now, and the next one doubled.
    pub fn wait(&mut self) -> Duration {
        let wait = self.0;
        self.0 = (self.0 * 2).min(LONGEST);
        wait
    }

    /// A channel lived: the next loss waits 1 second again.
    pub fn reset(&mut self) {
        self.0 = FIRST;
    }
}

/// Since when no channel lives.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Orphan(Option<Instant>);

impl Orphan {
    /// A channel lives.
    pub fn joined(&mut self) {
        self.0 = None;
    }

    /// The channel ended at `now`; an earlier end stays the start.
    pub fn lost(&mut self, now: Instant) {
        self.0.get_or_insert(now);
    }

    /// The runs are orphans at `now`.
    #[must_use]
    pub fn expired(&self, now: Instant) -> bool {
        self.0
            .is_some_and(|since| now.duration_since(since) >= ORPHAN)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k12_4_4_the_dial_waits_one_second_then_doubles_up_to_thirty() {
        let mut backoff = Backoff::default();
        let waits: Vec<u64> = (0..7).map(|_| backoff.wait().as_secs()).collect();
        assert_eq!(waits, vec![1, 2, 4, 8, 16, 30, 30]);
        backoff.reset();
        assert_eq!(backoff.wait(), FIRST);
    }

    #[test]
    fn k12_4_4_runs_become_orphans_600_seconds_after_the_first_loss() {
        let start = Instant::now();
        let mut orphan = Orphan::default();
        assert!(!orphan.expired(start + ORPHAN));
        orphan.lost(start);
        orphan.lost(start + Duration::from_secs(300));
        assert!(!orphan.expired(start + ORPHAN - Duration::from_secs(1)));
        assert!(orphan.expired(start + ORPHAN));
        orphan.joined();
        assert!(!orphan.expired(start + ORPHAN * 2));
    }
}
