//! Wait a bounded time for a data volume that the kernel finds late (OS3-R16).
//!
//! A USB disk or a slow controller can name its filesystem in `/dev/disk/by-uuid` after
//! `local-fs.target`. The wait is shared by all recorded volumes, so a boot with absent disks
//! waits once, not once for each disk.
use std::time::{Duration, Instant};

/// How long the mount waits for all recorded volumes together.
pub(crate) const LONGEST: Duration = Duration::from_secs(90);

/// The time between two looks at `/dev/disk/by-uuid`.
const STEP: Duration = Duration::from_millis(500);

/// True when `present` becomes true before `until`. `now` and `pause` are the clock.
pub(crate) fn arrived(
    mut present: impl FnMut() -> bool,
    mut now: impl FnMut() -> Instant,
    mut pause: impl FnMut(Duration),
    until: Instant,
) -> bool {
    loop {
        if present() {
            return true;
        }
        let at = now();
        if at >= until {
            return false;
        }
        pause((until - at).min(STEP));
    }
}

#[cfg(test)]
mod tests {
    use std::{
        cell::Cell,
        time::{Duration, Instant},
    };

    use super::{LONGEST, arrived};

    #[test]
    fn os3_r16_a_volume_that_arrives_late_within_the_bound_is_mounted() {
        let start = Instant::now();
        let clock = Cell::new(start);
        let looks = Cell::new(0_u32);
        let present = || {
            looks.set(looks.get() + 1);
            clock.get() >= start + Duration::from_secs(30)
        };

        let found = arrived(
            present,
            || clock.get(),
            |pause| clock.set(clock.get() + pause),
            start + LONGEST,
        );

        assert!(found);
        assert_eq!(looks.get(), 61);
    }

    #[test]
    fn os3_r16_an_absent_volume_stops_the_wait_at_the_bound() {
        let start = Instant::now();
        let clock = Cell::new(start);
        let paused = Cell::new(Duration::ZERO);

        let found = arrived(
            || false,
            || clock.get(),
            |pause| {
                paused.set(paused.get() + pause);
                clock.set(clock.get() + pause);
            },
            start + LONGEST,
        );

        assert!(!found);
        assert_eq!(paused.get(), LONGEST);
    }

    #[test]
    fn os3_r16_a_present_volume_does_not_wait() {
        let start = Instant::now();
        let found = arrived(|| true, || start, |_| panic!("no pause"), start);
        assert!(found);
    }
}
