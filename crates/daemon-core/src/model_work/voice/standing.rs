//! Version 2 of the answer of `model-permit` (Section 4): the limits that the daemon applies by itself.

use chrono::{DateTime, NaiveTime, Timelike, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Serialize};

pub const VERSION: u8 = 2;
const CLOCK: &str = "%H:%M";

/// When `end` is not after `start`, the hours go past midnight.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "HoursText", try_from = "HoursText")]
pub struct QuietHours {
    pub start: NaiveTime,
    pub end: NaiveTime,
    pub zone: Tz,
}

impl QuietHours {
    /// `start` is inside the quiet hours, `end` is not.
    #[must_use]
    pub fn contain(&self, now: DateTime<Utc>) -> bool {
        let local = now.with_timezone(&self.zone).time();
        let minute = |time: NaiveTime| time.hour() * 60 + time.minute();
        let (start, end, at) = (minute(self.start), minute(self.end), minute(local));
        if start < end {
            start <= at && at < end
        } else {
            at >= start || at < end
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct HoursText {
    start: String,
    end: String,
    zone: String,
}

impl From<QuietHours> for HoursText {
    fn from(hours: QuietHours) -> Self {
        Self {
            start: hours.start.format(CLOCK).to_string(),
            end: hours.end.format(CLOCK).to_string(),
            zone: hours.zone.name().to_owned(),
        }
    }
}

impl TryFrom<HoursText> for QuietHours {
    type Error = &'static str;

    fn try_from(text: HoursText) -> Result<Self, Self::Error> {
        let time = |text: &str| NaiveTime::parse_from_str(text, CLOCK).map_err(|_| "not HH:MM");
        let (start, end) = (time(&text.start)?, time(&text.end)?);
        if start == end {
            return Err("the quiet hours are empty");
        }
        let zone = text.zone.parse().map_err(|_| "not an IANA time zone")?;
        Ok(Self { start, end, zone })
    }
}

/// Why the hub does not permit a voice model.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Refused {
    OffInHub,
    Maintenance,
}

/// The policy of the device, without the limits that voice ignores: mains power, an active operator and the
/// automatic hold of the hub.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Standing {
    version: u8,
    permitted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    reason: Option<Refused>,
    memory_share: u8,
    quiet_hours: Option<QuietHours>,
}

/// Why no voice model may run now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    Refused(Refused),
    QuietHours,
}

impl Standing {
    #[must_use]
    pub const fn new(
        reason: Option<Refused>,
        memory_share: u8,
        quiet_hours: Option<QuietHours>,
    ) -> Self {
        Self {
            version: VERSION,
            permitted: reason.is_none(),
            reason,
            memory_share,
            quiet_hours,
        }
    }

    /// Refuses a version, a share or a pair of `permitted` and `reason` that the contract does not have.
    #[must_use]
    pub fn read(bytes: &[u8]) -> Option<Self> {
        serde_json::from_slice::<Self>(bytes)
            .ok()
            .filter(Self::holds)
    }

    #[must_use]
    pub fn holds(&self) -> bool {
        self.version == VERSION
            && (1..=100).contains(&self.memory_share)
            && self.permitted == self.reason.is_none()
    }

    /// The share of the memory, in percent, that voice models may use at `now`.
    ///
    /// # Errors
    /// [`Stop`] is the reason, not a failure.
    pub fn share(&self, now: DateTime<Utc>) -> Result<u8, Stop> {
        if let Some(reason) = self.reason {
            return Err(Stop::Refused(reason));
        }
        if self.quiet_hours.is_some_and(|hours| hours.contain(now)) {
            return Err(Stop::QuietHours);
        }
        Ok(self.memory_share)
    }
}
