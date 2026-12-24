//! When an automatic rollout may start a step: while "Update automatically" is on (ROL-046,
//! OD-W74) and in the window of the automatic rollouts, a rule with fields (ROL-048, MW-004).

use chrono::{DateTime, Datelike as _, NaiveTime, TimeDelta, TimeZone as _, Utc, Weekday};
use chrono_tz::Tz;

/// What the hub updates by itself (ROL-046). The default is `MachinesAndHub`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Automatically {
    Off,
    Machines,
    /// The machines, and the hub by the path of its kind (stage B of the plan, R-189).
    MachinesAndHub,
}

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

/// True when an automatic rollout may start a step at `now`: the setting is not `Off` (OD-W74),
/// and there is no window or `now` is in it. With `Off` the rollout stays open and its started
/// steps go on; its next step starts when the setting is on again.
#[must_use]
pub fn may_start(
    automatically: Automatically,
    window: Option<&Window>,
    now: DateTime<Utc>,
) -> bool {
    automatically != Automatically::Off && window.is_none_or(|window| window.open(now))
}
