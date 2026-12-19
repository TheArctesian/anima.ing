//! The `osUpdate` member of a `Batch`: what the updater of Anima OS says, as the daemon reads it
//! from `anima-os-update status` (K8 Section 4; R-905; AOS-026, AOS-034, AOS-046). It holds fixed
//! codes, versions and times only, never a job name, a container name, a path or other text from
//! the device. Only a daemon whose `daemonBuild.updater` is `anima_os` sends it; the hub only
//! reads it and answers it with no instruction (Decision 27).

#[cfg(test)]
mod tests;

use chrono::{DateTime, TimeDelta, Utc};
use serde::{Deserialize, Deserializer, Serialize};

use super::{Batch, Updater};

/// The furthest after the hub's clock that a restart notice may set its deadline (AOS-046), so
/// that a device that does not come back hides from NOT-010 for at most this long.
pub const MOST_RESTART_NOTICE: TimeDelta = TimeDelta::minutes(30);

/// The digits of a release: the UTC time of the release, as the signed feed writes it.
const RELEASE_DIGITS: usize = 14;

/// The most entries of `unattended.waitingOn`.
const MOST_HOLDS: usize = 16;

/// The minutes of a day: the longest window (`os/modules/updates.nix`).
const DAY_MINUTES: u16 = 1440;

/// The last second of the year 9999, the latest time that each client can show.
const LATEST_SECOND: i64 = 253_402_300_799;

/// The `osUpdate` member. Each time is in unix seconds.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchOsUpdate {
    /// The installed release; absent when the image does not record its release.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub release: Option<String>,
    /// The release that waits for its activation; absent when nothing waits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub staged: Option<String>,
    /// The channel of the image; a channel that this side does not know reads as absent.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "known_channel"
    )]
    pub channel: Option<OsChannel>,
    /// The last check of the signed feed; absent before the first (AOS-034).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked_at: Option<i64>,
    pub boot: BootState,
    /// Present only after a gate that waited for the hub (AOS-026).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hub_confirmed: Option<bool>,
    /// The result of the newest update; absent when the device gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<OsUpdateTry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unattended: Option<Unattended>,
    /// The notice of a restart that the device dispatched (AOS-046).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub restart: Option<RestartNotice>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OsChannel {
    Stable,
    Preview,
    Nightly,
}

/// The system that the device started (AOS-046). `unknown` is never healthy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BootState {
    /// The newest system that passed its gate.
    Current,
    /// The previous system, after a candidate fell back or a person rolled back.
    Fallback,
    /// The gate has not decided, and each code that this side does not know.
    #[serde(other)]
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsUpdateTry {
    pub version: String,
    pub result: OsUpdateResult,
    pub at: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OsUpdateResult {
    Current,
    RolledBack,
    Refused,
    /// A quarantined release (OS5-A2).
    Held,
    /// Each code that this side does not know.
    #[serde(other)]
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Unattended {
    pub enabled: bool,
    /// The daily window of an unattended restart, in device time; absent when not given.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<UnattendedWindow>,
    /// What holds the restart, as kinds; absent when not given, `[]` when nothing holds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting_on: Option<Vec<RestartHold>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnattendedWindow {
    /// `HH:MM`, 00:00 to 23:59.
    pub start: String,
    /// 1 to 1440.
    pub minutes: u16,
}

/// A kind of work that holds a restart. The names stay on the device.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestartHold {
    Job,
    Agent,
    Build,
    Upload,
    Container,
    Session,
    Reservation,
    Window,
    /// Each kind that this side does not know.
    #[serde(other)]
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestartNotice {
    pub reason: RestartReason,
    /// When the device expects to be back, at most [`MOST_RESTART_NOTICE`] after the hub's clock.
    pub deadline: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RestartReason {
    Update,
    Shutdown,
    /// A planned restart, and each reason that this side does not know.
    #[serde(other)]
    Planned,
}

impl BatchOsUpdate {
    /// Whether the member keeps K8 Section 4 at the hub's clock `now`.
    #[must_use]
    pub fn fits(&self, now: DateTime<Utc>) -> bool {
        let releases = [self.release.as_deref(), self.staged.as_deref()];
        releases
            .into_iter()
            .all(|release| release.is_none_or(is_release))
            && self.checked_at.is_none_or(is_time)
            && self
                .last
                .as_ref()
                .is_none_or(|last| is_release(&last.version) && is_time(last.at))
            && self.unattended.as_ref().is_none_or(Unattended::fits)
            && self.restart.as_ref().is_none_or(|notice| notice.fits(now))
    }

    /// The member as the hub keeps it: each kind of `waitingOn` once, in the order sent.
    #[must_use]
    pub fn accepted(mut self) -> Self {
        if let Some(holds) = self
            .unattended
            .as_mut()
            .and_then(|unattended| unattended.waiting_on.as_mut())
        {
            let mut seen = Vec::with_capacity(holds.len());
            holds.retain(|hold| {
                let first = !seen.contains(hold);
                seen.push(*hold);
                first
            });
        }
        self
    }
}

impl Unattended {
    fn fits(&self) -> bool {
        self.window.as_ref().is_none_or(UnattendedWindow::fits)
            && self
                .waiting_on
                .as_ref()
                .is_none_or(|holds| holds.len() <= MOST_HOLDS)
    }
}

impl UnattendedWindow {
    fn fits(&self) -> bool {
        (1..=DAY_MINUTES).contains(&self.minutes) && is_clock(&self.start)
    }
}

impl RestartNotice {
    /// A valid deadline at most [`MOST_RESTART_NOTICE`] after `now`; one that has passed is kept.
    #[must_use]
    pub fn fits(&self, now: DateTime<Utc>) -> bool {
        is_time(self.deadline)
            && DateTime::from_timestamp(self.deadline, 0)
                .is_some_and(|deadline| deadline <= now + MOST_RESTART_NOTICE)
    }
}

impl OsChannel {
    /// The channel of a K8 word, `None` for any other text.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "stable" => Some(Self::Stable),
            "preview" => Some(Self::Preview),
            "nightly" => Some(Self::Nightly),
            _ => None,
        }
    }
}

impl Batch {
    /// No `osUpdate`, or one that keeps K8 Section 4 in a batch whose `daemonBuild.updater` is
    /// `anima_os`: from each other daemon the member makes the batch `MALFORMED`.
    pub(super) fn os_update_fits(&self, now: DateTime<Utc>) -> bool {
        self.os_update.as_ref().is_none_or(|report| {
            self.daemon_build
                .as_ref()
                .is_some_and(|build| build.updater == Updater::AnimaOs)
                && report.fits(now)
        })
    }
}

/// 14 ASCII digits.
fn is_release(text: &str) -> bool {
    text.len() == RELEASE_DIGITS && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Unix seconds from 1970 to the end of the year 9999.
pub(crate) fn is_time(seconds: i64) -> bool {
    (0..=LATEST_SECOND).contains(&seconds)
}

/// `HH:MM` from 00:00 to 23:59.
fn is_clock(text: &str) -> bool {
    let Some((hours, minutes)) = text.split_once(':') else {
        return false;
    };
    let two_digits = |part: &str| part.len() == 2 && part.bytes().all(|byte| byte.is_ascii_digit());
    two_digits(hours)
        && two_digits(minutes)
        && hours.parse::<u8>().is_ok_and(|hours| hours < 24)
        && minutes.parse::<u8>().is_ok_and(|minutes| minutes < 60)
}

/// A channel this side knows, `None` for each other word (K8 Section 4).
fn known_channel<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<OsChannel>, D::Error> {
    let word = Option::<String>::deserialize(deserializer)?;
    Ok(word.as_deref().and_then(OsChannel::parse))
}
