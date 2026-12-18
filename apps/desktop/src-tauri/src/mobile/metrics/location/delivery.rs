//! Keep only the latest native reading. A failed upload never advances the acknowledgement.
use chrono::{DateTime, TimeDelta, Utc};
use daemon_core::wire::{LocationFix, LocationReport, LocationSource};

pub(super) fn position(
    reading: &serde_json::Value,
    last: Option<LocationReport>,
    now: DateTime<Utc>,
) -> Option<LocationReport> {
    let fix = LocationFix {
        source: if reading["gps"] == true {
            LocationSource::Gps
        } else {
            LocationSource::System
        },
        latitude: reading["latitude"].as_f64()?,
        longitude: reading["longitude"].as_f64()?,
        accuracy: reading["accuracy"].as_f64()?,
    };
    let report = LocationReport {
        at: DateTime::from_timestamp_millis(reading["time"].as_i64()?)?,
        fix: Some(fix),
    };
    if !report.valid(now) {
        return None;
    }
    if let Some(previous) = last {
        let elapsed = report.at - previous.at;
        if elapsed <= TimeDelta::zero() {
            return None;
        }
        if elapsed < TimeDelta::minutes(2) && previous.fix.is_some_and(|old| !significant(old, fix))
        {
            return None;
        }
    }
    Some(report)
}

fn significant(old: LocationFix, new: LocationFix) -> bool {
    let north = (new.latitude - old.latitude).to_radians();
    let east = (new.longitude - old.longitude).to_radians();
    let half_chord = (north / 2.0).sin().powi(2)
        + old.latitude.to_radians().cos()
            * new.latitude.to_radians().cos()
            * (east / 2.0).sin().powi(2);
    let metres = 12_742_000.0 * half_chord.sqrt().min(1.0).asin();
    metres >= old.accuracy.max(new.accuracy).max(50.0)
        || new.accuracy * 2.0 < old.accuracy
        || old.accuracy * 2.0 < new.accuracy
}

pub(super) fn withdrawal(stamp: &str, now: DateTime<Utc>) -> Option<LocationReport> {
    let at = DateTime::from_timestamp_millis(stamp.parse().ok()?)?;
    let report = LocationReport { at, fix: None };
    report.valid(now).then_some(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(seconds: i64, longitude: f64, accuracy: f64) -> serde_json::Value {
        serde_json::json!({"time": seconds * 1000, "latitude": 0, "longitude": longitude, "accuracy": accuracy})
    }

    #[test]
    fn offline_retry_uses_observation_time_until_expiry() {
        let now = DateTime::UNIX_EPOCH;
        let sample = reading(0, 1.0, 1500.0);
        let retry = position(&sample, None, now + TimeDelta::seconds(299)).unwrap();
        assert_eq!(retry.at, now);
        assert_eq!(retry.fix.map(|fix| fix.accuracy), Some(1500.0));
        assert!(position(&sample, None, now + TimeDelta::minutes(5)).is_none());
        assert!(position(&sample, Some(retry), now).is_none());
    }

    #[test]
    fn movement_accuracy_and_heartbeat_trigger_updates_but_jitter_does_not() {
        let now = DateTime::UNIX_EPOCH;
        let last = position(&reading(-60, 179.9999, 20.0), None, now);
        assert!(position(&reading(0, -179.9999, 20.0), last, now).is_none());
        assert!(position(&reading(0, 179.998, 20.0), last, now).is_some());
        assert!(position(&reading(0, 179.9999, 1500.0), last, now).is_some());
        assert!(position(&reading(-61, 0.0, 20.0), last, now).is_none());
        assert!(position(&reading(60, 179.9999, 20.0), last, now).is_some());
    }

    #[test]
    fn malformed_or_future_readings_never_replace_the_last_fix() {
        let now = DateTime::UNIX_EPOCH;
        assert!(position(&serde_json::json!({}), None, now).is_none());
        assert!(position(&reading(0, 181.0, 5.0), None, now).is_none());
        assert!(position(&reading(0, 1.0, -1.0), None, now).is_none());
        assert!(position(&reading(61, 1.0, 5.0), None, now).is_none());
    }

    #[test]
    fn restored_withdrawal_cannot_be_retimestamped_or_carry_a_fix() {
        let now = DateTime::UNIX_EPOCH;
        assert_eq!(
            withdrawal("0", now + TimeDelta::seconds(30)),
            Some(LocationReport { at: now, fix: None })
        );
        assert!(withdrawal("0", now + TimeDelta::hours(6)).is_some());
        assert!(withdrawal("0", now + TimeDelta::days(7)).is_none());
        assert!(withdrawal("invalid", now).is_none());
    }
}
