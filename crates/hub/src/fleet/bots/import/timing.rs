//! The schedule of a source as the schedule of a bot (THR-266): a time of day on days of the
//! week, or every N hours, in a time zone. A cron line, an RRULE of Orca or a short phrase of
//! Hermes that it cannot hold gives `None`, and the caller lists it in "Stays behind". Pure.

use chrono_tz::Tz;

use crate::fleet::bots::model::{Schedule, Weekday, When};

const WEEK: [Weekday; 7] = [
    Weekday::Sunday,
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
];
/// The most characters of a schedule that `left_out` shows.
const SHOWN_MAX: usize = 64;

/// The longest run of letters and digits in a schedule that `left_out` shows: the longest word of
/// a cron line or an RRULE (`BYMONTHDAY`) is shorter. A longer run can be a key or a token that a
/// source wrote where its schedule goes (TH224, finding 5).
const SHOWN_RUN: usize = 12;

/// The IANA name of `zone`, or `None` when it is not one.
pub(super) fn zone(zone: &str) -> Option<String> {
    zone.parse::<Tz>().ok().map(|tz| tz.name().to_owned())
}

/// The entry of "Stays behind" for a schedule that does not fit: `schedule <text>` when the text
/// is a plain schedule, else `schedule`.
pub(super) fn left_out(text: &str) -> String {
    let plain = text.chars().count() <= SHOWN_MAX
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || " */,-:=;".contains(c))
        && text
            .split(|c: char| !c.is_ascii_alphanumeric())
            .all(|run| run.len() <= SHOWN_RUN);
    if plain {
        format!("schedule {}", text.trim())
    } else {
        "schedule".to_owned()
    }
}

/// A cron line, an RRULE or a phrase such as `every 2h` or `every monday 9am`, in `zone`.
pub(super) fn schedule(text: &str, zone: &str) -> Option<Schedule> {
    let text = text.trim();
    let when = if text.contains("FREQ=") {
        rrule(text)
    } else if text.split_whitespace().count() == 5 {
        cron(text)
    } else {
        phrase(&text.to_ascii_lowercase())
    }?;
    Some(Schedule {
        when,
        time_zone: zone.to_owned(),
    })
}

fn number(text: &str, most: u32) -> Option<u32> {
    let fits = !text.is_empty() && text.len() <= 3 && text.bytes().all(|b| b.is_ascii_digit());
    fits.then(|| text.parse().ok())
        .flatten()
        .filter(|n| *n <= most)
}

fn at(hour: u32, minute: u32, days: Vec<Weekday>) -> When {
    let mut days = days;
    days.sort();
    days.dedup();
    When::At {
        time: format!("{hour:02}:{minute:02}"),
        days,
    }
}

fn every(hours: u32) -> Option<When> {
    let hours = i32::try_from(hours)
        .ok()
        .filter(|h| (1..=168).contains(h))?;
    Some(When::Every { hours })
}

/// `M H * * D`, or `M */N * * *` and `M * * * *` for every N hours.
fn cron(text: &str) -> Option<When> {
    let fields: Vec<&str> = text.split_whitespace().collect();
    let [minute, hour, "*", "*", days] = fields.as_slice() else {
        return None;
    };
    let minute = number(minute, 59)?;
    match (*hour, *days) {
        ("*", "*") => every(1),
        (hour, "*") if hour.starts_with("*/") => every(number(&hour[2..], 23)?),
        (hour, days) => Some(at(number(hour, 23)?, minute, cron_days(days)?)),
    }
}

fn cron_day(text: &str) -> Option<usize> {
    let names = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
    let lower = text.to_ascii_lowercase();
    names
        .iter()
        .position(|name| *name == lower)
        .or_else(|| number(text, 7).map(|n| n as usize % 7))
}

/// `*`, or a list of days and ranges such as `1-5` or `MON,WED`.
fn cron_days(text: &str) -> Option<Vec<Weekday>> {
    if text == "*" {
        return Some(WEEK.to_vec());
    }
    let mut days = Vec::new();
    for part in text.split(',') {
        match part.split_once('-') {
            Some((first, last)) => {
                let (first, last) = (cron_day(first)?, cron_day(last)?);
                let last = if last < first { last + 7 } else { last };
                days.extend((first..=last).map(|day| WEEK[day % 7]));
            }
            None => days.push(WEEK[cron_day(part)?]),
        }
    }
    Some(days)
}

/// `FREQ=HOURLY;INTERVAL=N`, `FREQ=DAILY;BYHOUR=H;BYMINUTE=M` or `FREQ=WEEKLY;BYDAY=MO,WE;…`.
/// Any other part, an interval on a day or a week, or more than one hour does not fit.
fn rrule(text: &str) -> Option<When> {
    let rule = text.lines().find(|line| line.contains("FREQ="))?;
    let rule = rule.trim().trim_start_matches("RRULE:");
    let (mut freq, mut interval, mut hour, mut minute, mut days) = ("", 1, None, 0, None);
    for part in rule.split(';').filter(|part| !part.is_empty()) {
        let (key, value) = part.split_once('=')?;
        match key {
            "FREQ" => freq = value,
            "INTERVAL" => interval = number(value, 168)?,
            "BYHOUR" => hour = Some(number(value, 23)?),
            "BYMINUTE" => minute = number(value, 59)?,
            "BYSECOND" if value == "0" => {}
            "BYDAY" => days = Some(rrule_days(value)?),
            "WKST" => {}
            _ => return None,
        }
    }
    match (freq, hour, days) {
        ("HOURLY", None, None) => every(interval),
        ("DAILY", Some(hour), None) if interval == 1 => Some(at(hour, minute, WEEK.to_vec())),
        ("WEEKLY" | "DAILY", Some(hour), Some(days)) if interval == 1 => {
            Some(at(hour, minute, days))
        }
        _ => None,
    }
}

fn rrule_days(text: &str) -> Option<Vec<Weekday>> {
    let names = ["SU", "MO", "TU", "WE", "TH", "FR", "SA"];
    text.split(',')
        .map(|day| names.iter().position(|name| *name == day).map(|n| WEEK[n]))
        .collect()
}

/// `every 2h`, `every 2 hours`, `every hour`, `every day at 9am`, `daily 09:30`,
/// `every monday 9am`, `every weekday at 17:00`.
fn phrase(text: &str) -> Option<When> {
    let words: Vec<&str> = text
        .split_whitespace()
        .filter(|word| !matches!(*word, "at" | "on"))
        .collect();
    match words.as_slice() {
        ["every", "hour"] => every(1),
        ["every", hours] => every(number(hours.strip_suffix('h')?, 168)?),
        ["every", hours, "hours" | "hour"] => every(number(hours, 168)?),
        ["daily", time] | ["every", "day", time] => {
            let (hour, minute) = clock(time)?;
            Some(at(hour, minute, WEEK.to_vec()))
        }
        ["every", day, time] => {
            let (hour, minute) = clock(time)?;
            Some(at(hour, minute, phrase_days(day)?))
        }
        _ => None,
    }
}

fn phrase_days(word: &str) -> Option<Vec<Weekday>> {
    if word == "weekday" {
        return Some(WEEK[1..6].to_vec());
    }
    let names = [
        "sunday",
        "monday",
        "tuesday",
        "wednesday",
        "thursday",
        "friday",
        "saturday",
    ];
    let day = names.iter().position(|name| *name == word)?;
    Some(vec![WEEK[day]])
}

/// `9am`, `9:30pm`, `09:30`, `17:00`: the hour and the minute.
fn clock(text: &str) -> Option<(u32, u32)> {
    let (text, offset) = match (text.strip_suffix("am"), text.strip_suffix("pm")) {
        (Some(text), _) => (text, Some(0)),
        (_, Some(text)) => (text, Some(12)),
        _ => (text, None),
    };
    let (hour, minute) = match text.split_once(':') {
        Some((hour, minute)) if minute.len() == 2 => (number(hour, 23)?, number(minute, 59)?),
        None if offset.is_some() => (number(text, 12)?, 0),
        _ => return None,
    };
    match offset {
        Some(offset) if (1..=12).contains(&hour) => Some((hour % 12 + offset, minute)),
        Some(_) => None,
        None => Some((hour, minute)),
    }
}
