//! Connections to the socket of `anima-link` that wait after an answer, for the next request of
//! any client of this daemon. The hub names its idle limit in `Keep-Alive: timeout=N`; a
//! connection waits until [`MARGIN`] before that, so the hub never closes one under a request.
use super::Connection;
use crate::hub::peer::{Expected, Peer};
use bytes::Bytes;
use http_body_util::Full;
use hyper::{HeaderMap, client::conn::http1::SendRequest};
use std::{
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

/// At most this many connections to one socket wait at once, so that two loops that ask at about
/// the same time both find one.
const WAITING: usize = 2;
const MARGIN: Duration = Duration::from_secs(2);

static KEPT: Mutex<Vec<Kept>> = Mutex::new(Vec::new());

/// A connection whose peer passed the checks when it was opened.
pub(super) struct Open {
    pub(super) sender: SendRequest<Full<Bytes>>,
    pub(super) peer: Peer,
    pub(super) _driver: Connection,
}

struct Kept {
    open: Open,
    socket: PathBuf,
    expected: Expected,
    until: Instant,
}

/// A waiting connection to `socket` that was opened for `expected`, if one is still in time.
pub(super) fn take(socket: &Path, expected: &Expected, now: Instant) -> Option<Open> {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    kept.retain(|waiting| waiting.until > now && !waiting.open.sender.is_closed());
    let at = kept
        .iter()
        .rposition(|waiting| waiting.socket == socket && &waiting.expected == expected)?;
    Some(kept.swap_remove(at).open)
}

/// Lets `open` wait until `until`; it is closed when [`WAITING`] connections to `socket` wait
/// already.
pub(super) fn keep(socket: &Path, expected: &Expected, open: Open, until: Instant) {
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    if kept
        .iter()
        .filter(|waiting| waiting.socket == socket)
        .count()
        < WAITING
    {
        kept.push(Kept {
            open,
            socket: socket.to_path_buf(),
            expected: expected.clone(),
            until,
        });
    }
}

/// Until when a connection may wait after an answer with `headers` that came at `now`: none
/// when the answer names no idle limit above [`MARGIN`], and none on macOS, which still opens a
/// connection for each request until a Mac proves the change (R-438).
pub(super) fn until(headers: &HeaderMap, now: Instant) -> Option<Instant> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let limit = headers
        .get("keep-alive")?
        .to_str()
        .ok()?
        .split(',')
        .find_map(|part| part.trim().strip_prefix("timeout="))?
        .parse::<u64>()
        .ok()?;
    let wait = Duration::from_secs(limit).checked_sub(MARGIN)?;
    (!wait.is_zero()).then(|| now + wait)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    fn named(value: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert("keep-alive", value.parse().expect("a header value"));
        headers
    }

    #[test]
    fn a_connection_waits_until_two_seconds_before_the_idle_limit_that_the_hub_names() {
        let now = Instant::now();
        let cases = [
            (Some("timeout=10"), Some(8)),
            (Some("max=100, timeout=5"), Some(3)),
            (Some("timeout=2"), None),
            (Some("timeout=soon"), None),
            (None, None),
        ];
        for (header, wait) in cases {
            let headers = header.map_or_else(HeaderMap::new, named);
            assert_eq!(
                until(&headers, now),
                wait.map(|seconds| now + Duration::from_secs(seconds)),
                "{header:?}"
            );
        }
    }
}
