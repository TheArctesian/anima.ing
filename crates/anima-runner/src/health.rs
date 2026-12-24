//! `anima-runner health` (K12 Section 2.3): the supervisor touches a mark of life in its volume
//! after each live check of the channel; the health check of the container passes while the mark
//! is fresh. It reads no token and opens no socket.

#[cfg(target_os = "linux")]
mod idle;
#[cfg(target_os = "linux")]
pub(crate) use idle::{advertise, draining};
#[cfg(target_os = "linux")]
pub use idle::{ready, withdraw};

use std::{
    path::Path,
    time::{Duration, SystemTime},
};

/// The name of the mark below the volume of the runner.
pub const MARK: &str = "alive";

/// The longest age of a fresh mark: three live checks of 15 seconds and some slack.
pub const FRESH: Duration = Duration::from_secs(90);

/// The mark was touched at `touched`, at most [`FRESH`] before `now`.
#[must_use]
pub fn fresh(touched: SystemTime, now: SystemTime) -> bool {
    now.duration_since(touched).map_or(true, |age| age <= FRESH)
}

/// Touches the mark of life.
///
/// # Errors
/// An I/O error of the volume.
pub fn touch(volume: &Path) -> std::io::Result<()> {
    std::fs::write(volume.join(MARK), b"")
}

/// The health of the runner whose volume is `volume`, now.
#[must_use]
pub fn healthy(volume: &Path) -> bool {
    std::fs::metadata(volume.join(MARK))
        .and_then(|mark| mark.modified())
        .is_ok_and(|touched| fresh(touched, SystemTime::now()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn k12_2_3_a_mark_older_than_ninety_seconds_is_not_healthy() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000);
        assert!(fresh(now - Duration::from_secs(90), now));
        assert!(!fresh(now - Duration::from_secs(91), now));
        assert!(
            fresh(now + Duration::from_secs(1), now),
            "a clock that steps back"
        );
    }

    #[test]
    fn k12_2_3_a_touched_volume_is_healthy_and_an_empty_one_is_not() {
        let volume = tempfile::tempdir().expect("a folder");
        assert!(!healthy(volume.path()));
        touch(volume.path()).expect("touched");
        assert!(healthy(volume.path()));
    }
}
