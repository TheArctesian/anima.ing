//! When the old model key stops (R-NEW-modelkeyoverlap).

use chrono::{DateTime, TimeDelta, Utc};

use crate::fleet::credentials::operational::{Version, VersionState};

/// How long the old key works after a rotation.
const OVERLAP: TimeDelta = TimeDelta::hours(1);

/// One hour after the end of the version just before the active one, when that version is
/// `superseded`; `None` when it is revoked, ended otherwise, or there is none.
#[must_use]
pub fn previous_ends_at(versions: &[Version]) -> Option<DateTime<Utc>> {
    let active = versions
        .iter()
        .find(|version| version.state == VersionState::Active)?;
    let before = versions
        .iter()
        .filter(|version| version.number < active.number)
        .max_by_key(|version| version.number)?;
    match before.state {
        VersionState::Superseded => before.ended_at.map(|ended| ended + OVERLAP),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(hour: u32) -> DateTime<Utc> {
        DateTime::from_timestamp(1_700_000_000 + i64::from(hour) * 3_600, 0).unwrap()
    }

    fn version(number: i32, state: VersionState, ended: Option<DateTime<Utc>>) -> Version {
        Version {
            number,
            state,
            created_at: at(0),
            created_by: "operator".to_owned(),
            ended_at: ended,
            rotated_at_provider: false,
        }
    }

    #[test]
    fn l1_9_a_rotation_ends_the_old_key_one_hour_later() {
        let versions = [
            version(2, VersionState::Active, None),
            version(1, VersionState::Superseded, Some(at(5))),
        ];
        assert_eq!(previous_ends_at(&versions), Some(at(6)));
    }

    #[test]
    fn l1_9_a_revoke_after_a_rotation_leaves_no_overlap() {
        let versions = [
            version(3, VersionState::Active, None),
            version(2, VersionState::Revoked, Some(at(7))),
            version(1, VersionState::Superseded, Some(at(5))),
        ];
        assert_eq!(previous_ends_at(&versions), None);
    }

    #[test]
    fn l1_9_the_first_version_has_no_previous_one() {
        assert_eq!(
            previous_ends_at(&[version(1, VersionState::Active, None)]),
            None
        );
        assert_eq!(previous_ends_at(&[]), None);
    }
}
