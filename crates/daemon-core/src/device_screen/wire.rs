//! Messages on the enrolled node end of a device screen (K4 §13).

use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

pub const NODE_PATH: &str = "/daemon/v3/device-screen";
pub const PROTOCOL: &str = "anima-device-screen-v1";
pub const MAX_HEADER: usize = 2 * 1024;
pub const CAPTURE_WINDOW_MS: u32 = 4000;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum NodeControl {
    CapturePermit { challenge: u32 },
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum HubControl {
    Audience { viewers: u32, joins: u64 },
    CapturePermit { challenge: u32, permit_ms: u32 },
}

/// Anchor a matching capture grant to the local send time. Delay cannot extend the grant.
#[must_use]
pub fn capture_deadline(sent: Instant, received: Instant, permit_ms: u32) -> Option<Instant> {
    if !(1..=CAPTURE_WINDOW_MS).contains(&permit_ms) {
        return None;
    }
    sent.checked_add(Duration::from_millis(u64::from(permit_ms)))
        .filter(|deadline| *deadline > received && received >= sent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_confirmation_cannot_refresh_a_capture_grant() {
        let sent = Instant::now();
        let halfway = sent + Duration::from_secs(2);
        let end = sent + Duration::from_secs(4);
        assert_eq!(capture_deadline(sent, halfway, 4000), Some(end));
        assert_eq!(capture_deadline(sent, end, 4000), None);
        assert_eq!(capture_deadline(sent, halfway, 4001), None);
    }
}
