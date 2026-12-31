use super::*;

fn at(text: &str) -> DateTime<Utc> {
    text.parse().unwrap()
}

fn nightly(zone: &str, time: &str) -> Schedule {
    Schedule {
        time_zone: zone.parse().unwrap(),
        at: time.parse().unwrap(),
        stops: false,
    }
}

fn copied(time: &str) -> History {
    History {
        copied: Some(at(time)),
        ..History::default()
    }
}

fn set(now: &str) -> Clock {
    Clock {
        now: at(now),
        set: true,
    }
}

#[test]
fn a_copy_runs_once_each_night_in_the_zone_of_the_server() {
    // 03:00 in Tokyo is 18:00 UTC of the day before.
    let schedule = nightly("Asia/Tokyo", "03:00:00");
    let before = copied("2026-06-09T18:05:00Z");
    let next = Due::Wait(Wait::Until(at("2026-06-10T18:00:00Z")));
    assert_eq!(schedule.due(set("2026-06-10T17:59:00Z"), &before), next);
    assert_eq!(schedule.due(set("2026-06-10T18:00:00Z"), &before), Due::Now);
}

#[test]
fn many_missed_nights_make_one_copy() {
    let schedule = nightly("UTC", "03:00:00");
    let now = set("2026-06-20T15:00:00Z");
    assert_eq!(schedule.due(now, &copied("2026-06-01T03:10:00Z")), Due::Now);
    assert_eq!(schedule.due(now, &History::default()), Due::Now);
    let next = Due::Wait(Wait::Until(at("2026-06-21T03:00:00Z")));
    assert_eq!(schedule.due(now, &copied("2026-06-20T14:59:00Z")), next);
}

#[test]
fn a_job_that_stops_something_waits_for_the_night_until_the_copy_is_old() {
    let schedule = Schedule {
        stops: true,
        ..nightly("UTC", "03:00:00")
    };
    let last = copied("2026-06-09T03:10:00Z");
    let night = Due::Wait(Wait::Night(at("2026-06-11T03:00:00Z")));
    assert_eq!(schedule.due(set("2026-06-10T05:00:00Z"), &last), Due::Now);
    assert_eq!(schedule.due(set("2026-06-10T12:00:00Z"), &last), night);
    assert_eq!(schedule.due(set("2026-06-11T12:00:00Z"), &last), Due::Now);
}

#[test]
fn a_place_that_stays_away_is_missed_after_six_hours() {
    let schedule = nightly("UTC", "03:00:00");
    let away = History {
        away_since: Some(at("2026-06-10T03:00:00Z")),
        ..copied("2026-06-09T03:10:00Z")
    };
    let missed = Due::Wait(Wait::Missed(at("2026-06-11T03:00:00Z")));
    assert_eq!(schedule.due(set("2026-06-10T08:45:00Z"), &away), Due::Now);
    assert_eq!(schedule.due(set("2026-06-10T09:15:00Z"), &away), missed);
    assert_eq!(schedule.due(set("2026-06-11T03:00:00Z"), &away), Due::Now);
}

#[test]
fn a_skipped_hour_and_a_repeated_hour_each_give_one_copy() {
    let schedule = nightly("Europe/Berlin", "02:30:00");
    // 29 March 2026: 02:00 becomes 03:00, which is 01:00 UTC.
    let spring = copied("2026-03-28T01:35:00Z");
    let skipped = Due::Wait(Wait::Until(at("2026-03-29T01:00:00Z")));
    assert_eq!(schedule.due(set("2026-03-29T00:59:00Z"), &spring), skipped);
    assert_eq!(schedule.due(set("2026-03-29T01:00:00Z"), &spring), Due::Now);
    // 25 October 2026: 02:30 comes at 00:30 UTC and again at 01:30 UTC.
    let next = Due::Wait(Wait::Until(at("2026-10-26T01:30:00Z")));
    assert_eq!(
        schedule.due(set("2026-10-25T01:30:00Z"), &copied("2026-10-25T00:31:00Z")),
        next
    );
}

#[test]
fn a_record_from_the_future_stops_nothing_once_the_clock_is_set() {
    let schedule = nightly("UTC", "03:00:00");
    let future = copied("2031-01-01T00:00:00Z");
    let now = set("2026-06-10T12:00:00Z");
    assert_eq!(schedule.due(now, &future), Due::Now);
    let unset = Clock { set: false, ..now };
    assert_eq!(schedule.due(unset, &future), Due::Wait(Wait::Clock));
    let past = copied("2026-06-01T00:00:00Z");
    assert_eq!(schedule.due(unset, &past), Due::Now);
}

#[test]
fn a_copy_that_keeps_failing_waits_longer_and_stops_after_four_tries() {
    let schedule = Schedule {
        stops: true,
        ..nightly("UTC", "03:00:00")
    };
    let turn = at("2026-06-10T03:00:00Z");
    let mut history = copied("2026-06-09T03:10:00Z");
    let mut now = turn;
    for pause in [15, 30, 60] {
        assert_eq!(schedule.due(Clock { now, set: true }, &history), Due::Now);
        history.begin((turn, now));
        // Also when the power failed and no result was recorded.
        if pause != 30 {
            history.record((turn, now), &Err(Reason::Incomplete.into()));
        }
        let again = now + TimeDelta::minutes(pause);
        let early = Clock {
            now: again - TimeDelta::minutes(1),
            set: true,
        };
        assert_eq!(schedule.due(early, &history), Due::Wait(Wait::Again(again)));
        now = again;
    }
    history.begin((turn, now));
    history.record((turn, now), &Err(Reason::Internal.into()));
    let missed = Due::Wait(Wait::Missed(at("2026-06-11T03:00:00Z")));
    assert_eq!(schedule.due(set("2026-06-11T02:59:00Z"), &history), missed);
    let next = at("2026-06-11T03:00:00Z");
    assert_eq!(
        schedule.due(set("2026-06-11T03:00:00Z"), &history),
        Due::Now
    );
    history.begin((next, next));
    assert_eq!(history.tries, 1);
}

#[test]
fn a_try_that_a_person_must_settle_is_not_repeated_in_the_same_night() {
    let schedule = nightly("UTC", "03:00:00");
    let turn = at("2026-06-10T03:00:00Z");
    for (reason, repeated) in [
        (Reason::KeyRefused, false),
        (Reason::Cancelled, false),
        (Reason::Busy, true),
    ] {
        let mut history = History::default();
        history.begin((turn, turn));
        history.record((turn, turn), &Err(reason.into()));
        let later = schedule.due(set("2026-06-10T04:00:00Z"), &history);
        assert_eq!(later == Due::Now, repeated, "{reason:?}");
    }
}

#[test]
fn an_absent_place_uses_up_no_try() {
    let schedule = nightly("UTC", "03:00:00");
    let turn = at("2026-06-10T03:00:00Z");
    let mut history = History::default();
    for quarter in 0..20 {
        let now = turn + TimeDelta::minutes(15 * quarter);
        assert_eq!(schedule.due(Clock { now, set: true }, &history), Due::Now);
        history.begin((turn, now));
        history.record((turn, now), &Err(Reason::TargetAway.into()));
    }
}
