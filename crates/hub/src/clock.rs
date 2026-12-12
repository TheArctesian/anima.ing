//! The hub's only source of the current time (CQ-021).

pub mod lease;

use chrono::{DateTime, Utc};

pub trait Clock: Send + Sync {
    fn now(&self) -> DateTime<Utc>;
}

/// The platform's suspend-aware monotonic tick, in nanoseconds.
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub(crate) fn continuous_tick() -> Option<i64> {
    use nix::time::{ClockId, clock_gettime};

    #[cfg(target_os = "linux")]
    let clock = ClockId::CLOCK_BOOTTIME;
    // Darwin CLOCK_MONOTONIC_RAW includes time spent asleep.
    #[cfg(target_os = "macos")]
    let clock = ClockId::from_raw(nix::libc::CLOCK_MONOTONIC_RAW);
    let time = clock_gettime(clock).ok()?;
    time.tv_sec()
        .checked_mul(1_000_000_000)?
        .checked_add(time.tv_nsec())
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
pub(crate) const fn continuous_tick() -> Option<i64> {
    None
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> DateTime<Utc> {
        Utc::now()
    }
}

pub struct FixedClock(pub DateTime<Utc>);

impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cq_021_fixed_clock_reports_its_instant() {
        let at = DateTime::from_timestamp(1_700_000_000, 0).unwrap();
        assert_eq!(FixedClock(at).now(), at);
    }
}
