//! When a token is presented, and whether that shows a person (hosted-mode.md HMD-062, SF-239).

use axum::http::HeaderMap;
use chrono::{DateTime, Utc};

/// The header of the web client: `yes` when a person used the page in the last minute, `no` when
/// the page asks by itself (K7). It opens nothing: a client that lies keeps its own session open
/// for as long as its requests could before, and never past the token's `expires_at`.
const ATTENDED_HEADER: &str = "anima-attended";

/// One use of a token: when, and whether only an open page asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::fleet::access) struct Seen {
    pub at: DateTime<Utc>,
    by_page: bool,
}

/// A request that says nothing of a person counts as use: a client of before, and any program.
impl From<DateTime<Utc>> for Seen {
    fn from(at: DateTime<Utc>) -> Self {
        Self { at, by_page: false }
    }
}

impl Seen {
    /// What an open page does by itself at `at`, such as the socket that it keeps open.
    pub(in crate::fleet::access) const fn by_page(at: DateTime<Utc>) -> Self {
        Self { at, by_page: true }
    }

    /// A request with `headers` at `at`.
    pub(in crate::fleet::access) fn of_headers(headers: &HeaderMap, at: DateTime<Utc>) -> Self {
        let by_page = headers
            .get(ATTENDED_HEADER)
            .is_some_and(|value| value == "no");
        Self { at, by_page }
    }

    /// Whether this is use of a token with the idle rule `idle_seconds`. Without a rule every
    /// request is: its last use only informs the operator.
    pub(in crate::fleet::access) const fn is_use(self, idle_seconds: Option<i32>) -> bool {
        idle_seconds.is_none() || !self.by_page
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hmd_062_only_a_page_that_says_no_person_is_there_is_no_use() {
        let at = DateTime::UNIX_EPOCH;
        let with = |value: &str| {
            let mut headers = HeaderMap::new();
            headers.insert(ATTENDED_HEADER, value.parse().unwrap());
            Seen::of_headers(&headers, at)
        };
        assert!(!with("no").is_use(Some(1800)));
        assert!(with("no").is_use(None), "a token with no idle rule");
        for other in ["yes", "", "NO"] {
            assert!(with(other).is_use(Some(1800)), "{other}");
        }
        assert!(Seen::of_headers(&HeaderMap::new(), at).is_use(Some(1800)));
        assert!(!Seen::by_page(at).is_use(Some(1800)));
    }
}
