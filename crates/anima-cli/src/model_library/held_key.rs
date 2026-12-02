//! The model key that the model address holds, and the rule that accepts a key of a caller (model-request.md
//! Sections 3 and 3.1). After a rotation the old value works until `previousEndsAt`; after a revoke it ends at
//! once. Pure: the time comes in as a parameter, and the fetch from the hub is the caller's.

use chrono::{DateTime, SecondsFormat, Utc};
use subtle::{Choice, ConstantTimeEq as _};
use zeroize::Zeroizing;

/// The answer of the hub to the fetch of the key. No `Debug`: it holds the value.
pub struct Fetched {
    pub version: i32,
    pub value: Zeroizing<String>,
    /// The end of the version before `version`; `None` after a revoke or when there is none.
    pub previous_ends_at: Option<DateTime<Utc>>,
}

/// One value with its version. No `Debug`: it holds the value.
struct Value {
    version: i32,
    bytes: Zeroizing<Vec<u8>>,
}

impl Value {
    fn of(fetched: &Fetched) -> Self {
        Self {
            version: fetched.version,
            bytes: Zeroizing::new(fetched.value.as_bytes().to_vec()),
        }
    }
}

/// At most two values: the active one, and the one before it until its end. No `Debug`.
pub struct HeldKey {
    current: Value,
    previous: Option<(Value, DateTime<Utc>)>,
}

/// What a key of a caller is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The active key.
    Current,
    /// The key before it, which works until `ends`: the answer has the header `Anima-Key-Ends`.
    Old { ends: DateTime<Utc> },
    /// `key_wrong`.
    Wrong,
}

impl HeldKey {
    /// The key at the start of the model address: only the active value, also during an overlap.
    #[must_use]
    pub fn first(fetched: &Fetched) -> Self {
        Self {
            current: Value::of(fetched),
            previous: None,
        }
    }

    /// Takes the answer of a later fetch. The old value stays only when it is the version just before the new
    /// one and `previous_ends_at` is later than `now`.
    pub fn update(&mut self, fetched: &Fetched, now: DateTime<Utc>) {
        let ends = fetched.previous_ends_at.filter(|ends| *ends > now);
        if fetched.version == self.current.version {
            // A revoke after a rotation ends the overlap: the hub then sends no end.
            self.previous = self
                .previous
                .take()
                .and_then(|(value, _)| Some((value, ends?)));
            return;
        }
        let old = std::mem::replace(&mut self.current, Value::of(fetched));
        self.previous = ends
            .filter(|_| old.version.checked_add(1) == Some(fetched.version))
            .map(|ends| (old, ends));
    }

    /// Compares `presented` with each held value in constant time.
    #[must_use]
    pub fn accept(&self, presented: &[u8], now: DateTime<Utc>) -> Verdict {
        let current: bool = self.current.bytes.as_slice().ct_eq(presented).into();
        let old = self.previous.as_ref().map_or_else(
            || (Choice::from(0), None),
            |(value, ends)| (value.bytes.as_slice().ct_eq(presented), Some(*ends)),
        );
        match (current, bool::from(old.0), old.1) {
            (true, _, _) => Verdict::Current,
            (false, true, Some(ends)) if ends > now => Verdict::Old { ends },
            _ => Verdict::Wrong,
        }
    }
}

/// The value of the header `Anima-Key-Ends`: RFC 3339, UTC.
#[must_use]
pub fn ends_header(ends: DateTime<Utc>) -> String {
    ends.to_rfc3339_opts(SecondsFormat::Secs, true)
}

#[cfg(test)]
mod tests {
    use chrono::{Duration, TimeZone as _};

    use super::*;

    fn at(minutes: i64) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 11, 28, 12, 0, 0).unwrap() + Duration::minutes(minutes)
    }

    fn fetched(version: i32, value: &str, previous_ends_at: Option<DateTime<Utc>>) -> Fetched {
        Fetched {
            version,
            value: Zeroizing::new(value.to_owned()),
            previous_ends_at,
        }
    }

    #[test]
    fn rtr_004_the_old_key_is_refused_after_the_hour_of_a_rotation() {
        let mut key = HeldKey::first(&fetched(1, "anima-mk-old", None));
        key.update(&fetched(2, "anima-mk-new", Some(at(60))), at(0));
        assert_eq!(key.accept(b"anima-mk-new", at(1)), Verdict::Current);
        assert_eq!(
            key.accept(b"anima-mk-old", at(59)),
            Verdict::Old { ends: at(60) }
        );
        assert_eq!(key.accept(b"anima-mk-old", at(60)), Verdict::Wrong);
        assert_eq!(key.accept(b"anima-mk-other", at(1)), Verdict::Wrong);
        assert_eq!(ends_header(at(60)), "2026-11-28T13:00:00Z");
    }

    #[test]
    fn rtr_004_a_revoke_ends_the_old_key_at_once_also_during_an_overlap() {
        let mut key = HeldKey::first(&fetched(1, "anima-mk-one", None));
        key.update(&fetched(2, "anima-mk-two", None), at(0));
        assert_eq!(key.accept(b"anima-mk-one", at(0)), Verdict::Wrong);

        let mut key = HeldKey::first(&fetched(1, "anima-mk-one", None));
        key.update(&fetched(2, "anima-mk-two", Some(at(60))), at(0));
        // The revoke of version 2 makes version 3 and ends each overlap.
        key.update(&fetched(3, "anima-mk-three", None), at(5));
        for old in [&b"anima-mk-one"[..], b"anima-mk-two"] {
            assert_eq!(key.accept(old, at(5)), Verdict::Wrong);
        }
        assert_eq!(key.accept(b"anima-mk-three", at(5)), Verdict::Current);
    }

    #[test]
    fn a_model_address_keeps_no_key_that_it_did_not_hold_just_before() {
        // A start during an overlap accepts only the new value.
        let key = HeldKey::first(&fetched(2, "anima-mk-two", Some(at(60))));
        assert_eq!(key.accept(b"anima-mk-one", at(0)), Verdict::Wrong);

        // Two rotations between two fetches: version 1 is not the one before version 3.
        let mut key = HeldKey::first(&fetched(1, "anima-mk-one", None));
        key.update(&fetched(3, "anima-mk-three", Some(at(60))), at(0));
        assert_eq!(key.accept(b"anima-mk-one", at(0)), Verdict::Wrong);

        // The same version again with no end drops the old value.
        let mut key = HeldKey::first(&fetched(1, "anima-mk-one", None));
        key.update(&fetched(2, "anima-mk-two", Some(at(60))), at(0));
        key.update(&fetched(2, "anima-mk-two", Some(at(60))), at(30));
        assert_eq!(
            key.accept(b"anima-mk-one", at(30)),
            Verdict::Old { ends: at(60) }
        );
        key.update(&fetched(2, "anima-mk-two", None), at(31));
        assert_eq!(key.accept(b"anima-mk-one", at(31)), Verdict::Wrong);
    }
}
