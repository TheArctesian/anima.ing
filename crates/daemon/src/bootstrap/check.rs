//! The check of the new daemon after the bootstrap, with the limits of the second unit (ROL-029,
//! ROL-030): it passes when, in 3 minutes, the daemon of this start wrote the mark of its own
//! check (it started, and the hub accepted one push from it); it fails at the third failed start,
//! at a stop, or at the end of the 3 minutes. The decision reads only systemd and the mark, never
//! the new program. Pure: the time is a parameter (CQ-021).

/// The time of the check (ROL-029), in milliseconds.
pub const CHECK_MS: u64 = 180_000;
/// The failed starts after which the machine rolls back (ROL-030).
pub const FAILED_STARTS: u32 = 3;
/// The largest mark file that is read.
pub const MAX_MARK_BYTES: usize = 128;

/// What systemd says of the daemon unit, and the mark of its check, at one moment.
#[derive(Clone, Copy, Debug)]
pub struct Observation<'a> {
    /// `ActiveState` of the unit.
    pub state: &'a str,
    /// `InvocationID` of the unit: a new one at each start.
    pub invocation: &'a str,
    /// `NRestarts` of the unit: the starts by `Restart=` since the last start that was asked for.
    pub restarts: u32,
    /// The text of the mark file, when it read.
    pub mark: Option<&'a str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    Waiting,
    Passed,
    Failed(Failure),
}

/// Why the new daemon did not pass its check: fixed causes, as K8 Section 8.1 names them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Failure {
    #[error("start_failed: the new daemon did not stay running ({FAILED_STARTS} failed starts)")]
    StartFailed,
    #[error("no_check: the new daemon did not pass its check in 3 minutes")]
    NoCheck,
    #[error("stopped: the new daemon unit stopped during its check")]
    Stopped,
}

/// One check of one version, from its start.
#[derive(Clone, Debug)]
pub struct Check {
    version: String,
    started_ms: u64,
    first_restarts: Option<u32>,
}

impl Check {
    #[must_use]
    pub fn new(version: &str, started_ms: u64) -> Self {
        Self {
            version: version.to_owned(),
            started_ms,
            first_restarts: None,
        }
    }

    /// The verdict at `now_ms` for what systemd shows.
    pub fn observe(&mut self, now_ms: u64, seen: Observation<'_>) -> Verdict {
        let first = *self.first_restarts.get_or_insert(seen.restarts);
        if seen.restarts.saturating_sub(first) >= FAILED_STARTS {
            return Verdict::Failed(Failure::StartFailed);
        }
        match seen.state {
            "active" if self.marked(seen) => return Verdict::Passed,
            // `activating` is also the wait of `Restart=` before the next start.
            "active" | "activating" | "deactivating" | "reloading" => {}
            _ => return Verdict::Failed(Failure::Stopped),
        }
        if now_ms.saturating_sub(self.started_ms) >= CHECK_MS {
            Verdict::Failed(Failure::NoCheck)
        } else {
            Verdict::Waiting
        }
    }

    fn marked(&self, seen: Observation<'_>) -> bool {
        is_invocation(seen.invocation)
            && seen
                .mark
                .and_then(mark_of)
                .is_some_and(|(version, invocation)| {
                    version == self.version && invocation == seen.invocation
                })
    }
}

/// The version and the invocation of a mark: exactly `<version> <invocation>` and a line break.
#[must_use]
pub fn mark_of(text: &str) -> Option<(&str, &str)> {
    let line = text.strip_suffix('\n')?;
    let (version, invocation) = line.split_once(' ')?;
    let plain = !version.is_empty()
        && version
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'+'));
    (plain && is_invocation(invocation)).then_some((version, invocation))
}

/// An `INVOCATION_ID` of systemd: 32 hexadecimal digits in lower case.
#[must_use]
pub fn is_invocation(text: &str) -> bool {
    text.len() == 32
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}
