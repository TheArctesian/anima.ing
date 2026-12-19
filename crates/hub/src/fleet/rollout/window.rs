//! The window of the automatic rollouts, a rule with fields (ROL-048, MW-004): a step of an
//! automatic rollout starts only in it.

use chrono::{DateTime, Datelike as _, NaiveTime, TimeDelta, TimeZone as _, Utc, Weekday};
use chrono_tz::Tz;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    /// The days on which the window opens, in the time zone.
    pub days: Vec<Weekday>,
    pub start: NaiveTime,
    /// 1 to 24.
    pub hours: u8,
    pub time_zone: Tz,
}

impl Window {
    /// True when `now` is in a window that opened on one of the days, today or the day before (a
    /// window can pass midnight). A start that a change of the clock skips opens no window that day.
    #[must_use]
    pub fn open(&self, now: DateTime<Utc>) -> bool {
        let local = now.with_timezone(&self.time_zone).date_naive();
        let length = TimeDelta::hours(i64::from(self.hours));
        [local.pred_opt(), Some(local)]
            .into_iter()
            .flatten()
            .filter(|day| self.days.contains(&day.weekday()))
            .filter_map(|day| {
                self.time_zone
                    .from_local_datetime(&day.and_time(self.start))
                    .earliest()
            })
            .any(|opens| {
                let opens = opens.with_timezone(&Utc);
                opens <= now && now < opens + length
            })
    }
}

/// True when an automatic rollout may start a step at `now`: no window, or `now` is in it.
#[must_use]
pub fn may_start(window: Option<&Window>, now: DateTime<Utc>) -> bool {
    window.is_none_or(|window| window.open(now))
}
