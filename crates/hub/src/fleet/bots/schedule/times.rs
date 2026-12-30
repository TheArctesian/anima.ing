//! The times of a schedule (THR-266): a time of day on days of the week, or an interval of 1 to
//! 168 hours, in the time zone of the bot. Pure: each function takes the instant it reads from.
//!
//! The times are times of the wall clock of the time zone, so a change of daylight saving time
//! moves no time of day: 03:30 stays 03:30. A time that the clock skips (the spring change) comes
//! as late as the gap is long: 02:30 in a gap of one hour is 03:30. A time that the clock shows two
//! times (the autumn change) is the first of the two. An interval counts hours of the wall clock
//! from midnight of Monday 2001-01-01 in the time zone, so "each 6 hours" is 00:00, 06:00, 12:00 and
//! 18:00 on each day, also on a day of a change; two times that fall on one instant are one time.

use chrono::{DateTime, Datelike, NaiveDate, NaiveDateTime, NaiveTime, TimeDelta, TimeZone, Utc};
use chrono_tz::Tz;

use crate::fleet::bots::model::{Schedule, Weekday, When};

/// The longest step between two times of a schedule is a week and one hour (168 hours, or one day
/// of the week, across a change of the clock). A due time is looked for this far back at most, so
/// a hub that was down for a month reads one week of times, not a month.
const LOOK_BACK: TimeDelta = TimeDelta::days(8);

/// The start of the count of an interval: midnight of a Monday, on the wall clock of the zone.
fn interval_start() -> NaiveDateTime {
    NaiveDate::from_ymd_opt(2001, 1, 1)
        .and_then(|day| day.and_hms_opt(0, 0, 0))
        .unwrap_or_default()
}

/// The first time of `schedule` after `after`. `None` when the stored time or time zone cannot
/// be read, which the check of a definition never lets through.
#[must_use]
pub fn next_after(schedule: &Schedule, after: DateTime<Utc>) -> Option<DateTime<Utc>> {
    let zone: Tz = schedule.time_zone.parse().ok()?;
    match &schedule.when {
        When::At { time, days } => {
            let time = NaiveTime::parse_from_str(time, "%H:%M").ok()?;
            next_at(zone, (time, days), after)
        }
        When::Every { hours } => next_every(zone, i64::from(*hours), after),
    }
}

/// The next `count` times of `schedule` after `now`, in order.
#[must_use]
pub fn upcoming(schedule: &Schedule, now: DateTime<Utc>, count: usize) -> Vec<DateTime<Utc>> {
    let mut times = Vec::with_capacity(count);
    let mut after = now;
    while times.len() < count {
        let Some(next) = next_after(schedule, after) else {
            break;
        };
        times.push(next);
        after = next;
    }
    times
}

/// The times of `schedule` after `since` and not after `now`, in order. The last one gives the one
/// run, however many the hub missed (THR-266); the others are the missed ones (THR-298).
#[must_use]
pub fn came(schedule: &Schedule, since: DateTime<Utc>, now: DateTime<Utc>) -> Vec<DateTime<Utc>> {
    let mut after = since.max(now - LOOK_BACK);
    let mut times = Vec::new();
    while let Some(next) = next_after(schedule, after).filter(|next| *next <= now) {
        times.push(next);
        after = next;
    }
    times
}

/// The day of `at` in the time zone of `schedule`; the day in UTC when the zone cannot be read.
#[must_use]
pub fn day_of(schedule: &Schedule, at: DateTime<Utc>) -> NaiveDate {
    schedule.time_zone.parse::<Tz>().map_or_else(
        |_| at.date_naive(),
        |zone| at.with_timezone(&zone).date_naive(),
    )
}

const fn weekday(day: chrono::Weekday) -> Weekday {
    match day {
        chrono::Weekday::Mon => Weekday::Monday,
        chrono::Weekday::Tue => Weekday::Tuesday,
        chrono::Weekday::Wed => Weekday::Wednesday,
        chrono::Weekday::Thu => Weekday::Thursday,
        chrono::Weekday::Fri => Weekday::Friday,
        chrono::Weekday::Sat => Weekday::Saturday,
        chrono::Weekday::Sun => Weekday::Sunday,
    }
}

fn next_at(
    zone: Tz,
    (time, days): (NaiveTime, &[Weekday]),
    after: DateTime<Utc>,
) -> Option<DateTime<Utc>> {
    let first = after.with_timezone(&zone).date_naive().pred_opt()?;
    first
        .iter_days()
        .take(10)
        .filter(|day| days.contains(&weekday(day.weekday())))
        .filter_map(|day| instant(zone, day.and_time(time)))
        .find(|at| *at > after)
}

fn next_every(zone: Tz, hours: i64, after: DateTime<Utc>) -> Option<DateTime<Utc>> {
    if hours < 1 {
        return None;
    }
    let start = interval_start();
    let step = TimeDelta::hours(hours);
    let local = after.with_timezone(&zone).naive_local();
    let steps = (local - start).num_hours().div_euclid(hours);
    (steps - 1..steps + 4)
        .filter_map(|k| instant(zone, start + step * i32::try_from(k).ok()?))
        .find(|at| *at > after)
}

/// The instant of a time of the wall clock of `zone`: the first of two, or, in a gap, the time
/// with the offset from before the gap, which is as late as the gap is long.
fn instant(zone: Tz, local: NaiveDateTime) -> Option<DateTime<Utc>> {
    if let Some(at) = zone.from_local_datetime(&local).earliest() {
        return Some(at.with_timezone(&Utc));
    }
    let before = zone
        .from_local_datetime(&(local - TimeDelta::days(1)))
        .earliest()?;
    let offset = TimeDelta::seconds(i64::from(
        chrono::Offset::fix(before.offset()).local_minus_utc(),
    ));
    Some((local - offset).and_utc())
}
