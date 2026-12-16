//! The device policy of a compute node (CAP-010 to CAP-012). Pure.

use chrono::{DateTime, NaiveTime, Timelike, Utc};
use chrono_tz::Tz;
use thiserror::Error;

/// All of the usable memory (CAP-005): the fit estimate keeps its own overhead, so the share
/// adds no second margin (R-335).
pub const DEFAULT_MEMORY_SHARE: u8 = 100;
/// In percent of the free disk (R-335); the disk reserve of the daemon always wins (model-work
/// contract, Section 7).
pub const DEFAULT_DISK_SHARE: u8 = 75;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DevicePolicy {
    pub memory_share: u8,
    pub disk_share: u8,
    pub quiet_hours: Option<QuietHours>,
    /// Model work only on mains power (CAP-011). On by default: a computer with no battery
    /// always reads mains, so the default changes nothing for it.
    pub mains_only: bool,
    /// No new model work while the operator is active at the node (CAP-012).
    pub idle_only: bool,
    /// Decline both roles in a pool, while keeping local work available.
    pub local_only: bool,
}

impl Default for DevicePolicy {
    fn default() -> Self {
        Self {
            memory_share: DEFAULT_MEMORY_SHARE,
            disk_share: DEFAULT_DISK_SHARE,
            quiet_hours: None,
            mains_only: true,
            idle_only: false,
            local_only: false,
        }
    }
}

/// When `end` is not after `start`, the hours go past midnight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

#[derive(Clone, Copy, Debug, Error, PartialEq, Eq)]
pub enum PolicyError {
    #[error("the memory share must be 1 to 100 percent")]
    MemoryShare,
    #[error("the disk share must be 1 to 100 percent")]
    DiskShare,
    #[error("the quiet hours must start and end at different times")]
    EmptyQuietHours,
    #[error("a time must be HH:MM")]
    Time,
    #[error("the time zone is not an IANA name")]
    Zone,
}

impl DevicePolicy {
    /// # Errors
    /// [`PolicyError`] names the first value out of range.
    pub fn checked(self) -> Result<Self, PolicyError> {
        if !(1..=100).contains(&self.memory_share) {
            return Err(PolicyError::MemoryShare);
        }
        if !(1..=100).contains(&self.disk_share) {
            return Err(PolicyError::DiskShare);
        }
        if self
            .quiet_hours
            .is_some_and(|hours| hours.start == hours.end)
        {
            return Err(PolicyError::EmptyQuietHours);
        }
        Ok(self)
    }
}

/// Quiet hours from the text `HH:MM`, `HH:MM` and an IANA time zone.
///
/// # Errors
/// [`PolicyError::Time`] or [`PolicyError::Zone`].
pub fn quiet_hours(start: &str, end: &str, zone: &str) -> Result<QuietHours, PolicyError> {
    let time =
        |text: &str| NaiveTime::parse_from_str(text.trim(), "%H:%M").map_err(|_| PolicyError::Time);
    Ok(QuietHours {
        start: time(start)?,
        end: time(end)?,
        zone: zone.trim().parse().map_err(|_| PolicyError::Zone)?,
    })
}
