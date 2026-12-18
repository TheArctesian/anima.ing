//! The request of the daemon to the second unit: the version that the hub told, and whether the
//! operator pressed "Try again" (ROL-032). It is data, never a path, a command or a file name
//! (ROL-009). The second unit reads it as hostile input: bounded, exact fields, a version of the
//! form of BLD-002.

use release_record::Version;
use serde::{Deserialize, Serialize};

/// The most bytes of a request; a real one is under 64.
pub const MAX_REQUEST_BYTES: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    pub version: Version,
    /// True only for the `again` of the hub's instruction (K8 Section 8.2).
    pub again: bool,
    /// The time of the request in ms since the Unix epoch: two requests for one version differ,
    /// and the second unit takes each request once.
    pub id: u64,
}

impl Request {
    /// The bytes that the daemon writes.
    #[must_use]
    pub fn bytes(self) -> Vec<u8> {
        // A struct of a version and a bool always serialises.
        serde_json::to_vec(&self).unwrap_or_default()
    }
}

/// The request in `raw`, or `None` for each text that is not exactly one request.
#[must_use]
pub fn parse(raw: &[u8]) -> Option<Request> {
    if raw.len() > MAX_REQUEST_BYTES {
        return None;
    }
    serde_json::from_slice(raw).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn request() -> Request {
        Request {
            version: "0.3.0".parse().unwrap(),
            again: false,
            id: 1_800_000_000_000,
        }
    }

    #[test]
    fn rol_009_a_request_reads_back_and_names_only_a_version() {
        let bytes = request().bytes();
        assert_eq!(
            bytes,
            br#"{"version":"0.3.0","again":false,"id":1800000000000}"#
        );
        assert_eq!(parse(&bytes), Some(request()));
    }

    #[test]
    fn rol_010_each_hostile_request_is_refused() {
        let cases: [&[u8]; 15] = [
            b"",
            b"\xff\xfe",
            b"[]",
            b"null",
            br#"{"version":"0.3.0","again":false}"#,
            br#"{"version":"0.3.0","again":false,"id":-1}"#,
            br#"{"version":"0.3.0","again":false,"id":1,"path":"/etc/shadow"}"#,
            br#"{"version":"0.3.0","again":"no","id":1}"#,
            br#"{"version":"0.03.0","again":false,"id":1}"#,
            br#"{"version":"0.3","again":false,"id":1}"#,
            br#"{"version":"v0.3.0","again":false,"id":1}"#,
            br#"{"version":"0.3.0 ","again":false,"id":1}"#,
            br#"{"version":3,"again":false,"id":1}"#,
            br#"{"version":"0.3.0","again":false,"id":1,"version":"9.9.9"}"#,
            br#"{"version":"0.3.0","again":1,"id":1}"#,
        ];
        for raw in cases {
            assert_eq!(parse(raw), None, "{}", String::from_utf8_lossy(raw));
        }
        let mut long = request().bytes();
        long.truncate(long.len() - 1);
        long.extend(std::iter::repeat_n(b' ', MAX_REQUEST_BYTES));
        long.push(b'}');
        assert_eq!(parse(&long), None, "a request over the bound is not read");
    }

    proptest! {
        #![proptest_config(ProptestConfig { cases: 4000, ..ProptestConfig::default() })]

        /// Mutations of a valid request: the parser never panics, and each value that it takes
        /// came from bytes that are a request of the exact form.
        #[test]
        fn rol_010_the_parser_takes_only_exact_requests(
            edits in prop::collection::vec((any::<prop::sample::Index>(), any::<u8>()), 0..6),
            cut in any::<prop::sample::Index>(),
            garbage in prop::collection::vec(any::<u8>(), 0..64),
        ) {
            let mut raw = request().bytes();
            for (place, byte) in edits {
                let at = place.index(raw.len());
                raw[at] = byte;
            }
            raw.truncate(cut.index(raw.len() + 1));
            raw.extend(garbage);
            if let Some(read) = parse(&raw) {
                prop_assert_eq!(parse(&read.bytes()), Some(read));
                prop_assert!(raw.len() <= MAX_REQUEST_BYTES);
            }
        }
    }
}
