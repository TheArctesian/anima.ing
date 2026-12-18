//! The pure rules of the schedule (THR-264 to THR-266, THR-279, THR-280; OD-THR133): the times
//! of the wall clock across the changes of daylight saving time, the days of the week, the
//! interval, and one time for many missed ones. The verdict on a time is [`gating`].

use chrono::{DateTime, TimeZone, Utc};
use uuid::Uuid;

mod gating;

use super::{
    node::Node,
    times::{latest_due, next_after, upcoming},
};
use crate::fleet::bots::model::{Bot, Definition, Place, Program, Schedule, Terms, Weekday, When};

pub(super) const INSTRUCTIONS: &str = "INSTRUCTIONS-MARKER-th190";

pub(super) const NONE: Vec<DateTime<Utc>> = Vec::new();

pub(super) fn utc(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

fn at(time: &str, days: &[Weekday], zone: &str) -> Schedule {
    Schedule {
        when: When::At {
            time: time.to_owned(),
            days: days.to_vec(),
        },
        time_zone: zone.to_owned(),
    }
}

pub(super) fn every(hours: i32, zone: &str) -> Schedule {
    Schedule {
        when: When::Every { hours },
        time_zone: zone.to_owned(),
    }
}

const EACH_DAY: [Weekday; 7] = [
    Weekday::Monday,
    Weekday::Tuesday,
    Weekday::Wednesday,
    Weekday::Thursday,
    Weekday::Friday,
    Weekday::Saturday,
    Weekday::Sunday,
];

pub(super) fn bot(place: Place, schedule: Schedule) -> Bot {
    let made = Utc.with_ymd_and_hms(2026, 12, 1, 0, 0, 0).unwrap();
    Bot {
        id: Uuid::now_v7().into(),
        definition: Definition {
            name: "nightly".to_owned(),
            program: Program::Codex,
            local_model: None,
            project: Uuid::now_v7().into(),
            repository: Uuid::now_v7().into(),
            place: place.clone(),
            instructions: INSTRUCTIONS.to_owned(),
            schedule: Some(schedule),
            events: Vec::new(),
            workers: 1,
        },
        askers: Vec::new(),
        paused: false,
        skipped_while_paused: 0,
        active_run: None,
        active_device: None,
        terms: Some(Terms {
            at: made,
            revision: 1,
            program: Program::Codex,
            place,
        }),
        hub_sign_in: true,
        revision: 2,
        created_at: made,
        changed_at: made,
    }
}

pub(super) fn node_bot() -> Bot {
    let place = Place::Node {
        device: Uuid::now_v7().into(),
        folder: "/home/me/repo".to_owned(),
    };
    bot(place, every(1, "UTC"))
}

pub(super) const READY: Node = Node {
    up: true,
    takes_work: Some(true),
    threads_here: Some(true),
};

#[test]
fn thr_266_a_time_of_day_comes_on_its_days_only() {
    let schedule = at(
        "03:30",
        &[Weekday::Monday, Weekday::Friday],
        "Europe/Berlin",
    );
    // Sunday 2026-12-06 noon: Monday 03:30 in Berlin (UTC+1), then Friday, then Monday.
    let times = upcoming(&schedule, utc("2026-12-06T12:00:00Z"), 3);
    assert_eq!(
        times,
        vec![
            utc("2026-12-07T02:30:00Z"),
            utc("2026-12-11T02:30:00Z"),
            utc("2026-12-14T02:30:00Z"),
        ]
    );
}

#[test]
fn thr_266_a_time_of_day_keeps_its_hour_across_both_changes_of_the_clock() {
    let schedule = at("09:00", &EACH_DAY, "Europe/Berlin");
    let spring = upcoming(&schedule, utc("2026-03-28T00:00:00Z"), 2);
    assert_eq!(
        spring,
        vec![utc("2026-03-28T08:00:00Z"), utc("2026-03-29T07:00:00Z")],
        "09:00 CET, then 09:00 CEST"
    );
    let autumn = upcoming(&schedule, utc("2026-10-24T00:00:00Z"), 2);
    assert_eq!(
        autumn,
        vec![utc("2026-10-24T07:00:00Z"), utc("2026-10-25T08:00:00Z")],
        "09:00 CEST, then 09:00 CET"
    );
}

#[test]
fn thr_266_a_time_in_the_spring_gap_comes_as_late_as_the_gap_is_long() {
    let schedule = at("02:30", &EACH_DAY, "Europe/Berlin");
    // 2026-03-29: the clock goes from 02:00 CET to 03:00 CEST. 02:30 is 03:30 CEST.
    let next = next_after(&schedule, utc("2026-03-28T12:00:00Z"));
    assert_eq!(next, Some(utc("2026-03-29T01:30:00Z")));
    // A gap of 30 minutes: Lord Howe Island, 2026-10-04, 02:00 becomes 02:30.
    let half = at("02:15", &EACH_DAY, "Australia/Lord_Howe");
    let next = next_after(&half, utc("2026-10-03T12:00:00Z"));
    assert_eq!(next, Some(utc("2026-10-03T15:45:00Z")), "02:45 at UTC+11");
}

#[test]
fn thr_266_a_time_that_the_clock_shows_twice_comes_once_at_the_first() {
    let schedule = at("02:30", &EACH_DAY, "Europe/Berlin");
    // 2026-10-25: 02:30 is first CEST (00:30Z), then CET (01:30Z).
    let times = upcoming(&schedule, utc("2026-10-24T12:00:00Z"), 2);
    assert_eq!(
        times,
        vec![utc("2026-10-25T00:30:00Z"), utc("2026-10-26T01:30:00Z")]
    );
}

#[test]
fn thr_266_an_interval_counts_hours_of_the_wall_clock_from_midnight() {
    let schedule = every(6, "Europe/Berlin");
    // The day of the spring change: 00:00 CET, then 06:00, 12:00 and 18:00 CEST.
    let times = upcoming(&schedule, utc("2026-03-28T22:00:00Z"), 4);
    assert_eq!(
        times,
        vec![
            utc("2026-03-28T23:00:00Z"),
            utc("2026-03-29T04:00:00Z"),
            utc("2026-03-29T10:00:00Z"),
            utc("2026-03-29T16:00:00Z"),
        ]
    );
}

#[test]
fn thr_266_each_hour_across_the_changes_never_gives_one_instant_twice() {
    let schedule = every(1, "Europe/Berlin");
    // Spring: 02:00 does not exist and becomes 03:00 CEST, which is the next hour too.
    let spring = upcoming(&schedule, utc("2026-03-29T00:30:00Z"), 2);
    assert_eq!(
        spring,
        vec![utc("2026-03-29T01:00:00Z"), utc("2026-03-29T02:00:00Z")]
    );
    // Autumn: 02:00 is the first 02:00 (CEST); the next hour of the wall clock is 03:00 CET.
    let autumn = upcoming(&schedule, utc("2026-10-24T23:30:00Z"), 2);
    assert_eq!(
        autumn,
        vec![utc("2026-10-25T00:00:00Z"), utc("2026-10-25T02:00:00Z")]
    );
}

#[test]
fn thr_266_an_interval_of_a_week_is_monday_midnight() {
    let schedule = every(168, "America/New_York");
    let times = upcoming(&schedule, utc("2026-12-08T12:00:00Z"), 2);
    assert_eq!(
        times,
        vec![utc("2026-12-14T05:00:00Z"), utc("2026-12-21T05:00:00Z")]
    );
}

#[test]
fn thr_266_many_missed_times_give_one_time_the_last() {
    let schedule = every(1, "UTC");
    let since = utc("2026-12-08T09:00:00Z");
    assert_eq!(
        latest_due(&schedule, since, utc("2026-12-08T12:20:00Z")),
        Some(utc("2026-12-08T12:00:00Z")),
        "10:00, 11:00 and 12:00 were missed: one time"
    );
    assert_eq!(
        latest_due(&schedule, since, utc("2026-12-08T09:59:59Z")),
        None,
        "no time came"
    );
    assert_eq!(
        latest_due(&schedule, since, utc("2026-12-08T10:00:00Z")),
        Some(utc("2026-12-08T10:00:00Z")),
        "a time comes at its second"
    );
    let month = utc("2026-11-08T09:00:00Z");
    assert_eq!(
        latest_due(&schedule, month, utc("2026-12-08T12:20:00Z")),
        Some(utc("2026-12-08T12:00:00Z")),
        "a hub that was down for a month"
    );
}

#[test]
fn thr_266_a_weekly_time_missed_for_a_month_is_still_found() {
    let schedule = at("03:30", &[Weekday::Monday], "Europe/Berlin");
    let due = latest_due(
        &schedule,
        utc("2026-11-01T00:00:00Z"),
        utc("2026-12-08T12:00:00Z"),
    );
    assert_eq!(due, Some(utc("2026-12-07T02:30:00Z")));
}

#[test]
fn a_time_zone_that_is_not_known_gives_no_time() {
    let schedule = every(1, "Mars/Olympus");
    assert_eq!(next_after(&schedule, utc("2026-12-08T12:00:00Z")), None);
    assert_eq!(upcoming(&schedule, utc("2026-12-08T12:00:00Z"), 5), NONE);
}
