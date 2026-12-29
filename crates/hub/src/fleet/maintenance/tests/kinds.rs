//! Each kind of rule, and windows that run past midnight (MW-002, MW-004).

use super::*;

#[test]
fn mw_004_a_manual_rule_is_never_active_on_its_own() {
    assert!(!is_active(
        &WindowRule::Manual,
        UTC,
        at("2026-11-04T09:00:00Z")
    ));
}

#[test]
fn mw_004_a_stored_duration_beyond_seven_days_is_clamped_and_stays_fast() {
    let rule = monthly(&[2], "00:00", u32::MAX);
    let started = std::time::Instant::now();
    assert!(is_active(&rule, UTC, at("2026-11-08T23:00:00Z")));
    assert!(!is_active(&rule, UTC, at("2026-11-12T00:00:00Z")));
    assert!(
        started.elapsed() < std::time::Duration::from_millis(50),
        "{:?}",
        started.elapsed()
    );
}

#[test]
fn mw_004_a_single_window_starts_inclusive_and_ends_exclusive() {
    let rule = WindowRule::Single {
        starts_at: at("2026-11-04T09:00:00Z"),
        ends_at: at("2026-11-04T10:00:00Z"),
    };
    assert_eq!(
        states(
            &rule,
            AUCKLAND,
            &[
                "2026-11-04T08:59:59Z",
                "2026-11-04T09:00:00Z",
                "2026-11-04T09:59:59Z",
                "2026-11-04T10:00:00Z",
            ]
        ),
        [false, true, true, false]
    );
}

#[test]
fn mw_004_an_interval_window_repeats_every_n_days_from_its_first_start() {
    let rule = WindowRule::RecurringInterval {
        first_start_at: at("2026-11-01T00:00:00Z"),
        every_days: 3,
        duration_minutes: 60,
    };
    assert_eq!(
        states(
            &rule,
            UTC,
            &[
                "2026-10-29T00:30:00Z",
                "2026-11-01T00:00:00Z",
                "2026-11-01T00:59:59Z",
                "2026-11-01T01:00:00Z",
                "2026-11-02T00:30:00Z",
                "2026-11-04T00:30:00Z",
                "2026-11-07T00:30:00Z",
                "2026-11-08T00:30:00Z",
            ]
        ),
        [false, true, true, false, false, true, true, false]
    );
}

#[test]
fn mw_001_an_interval_window_keeps_its_local_time_across_a_daylight_saving_change() {
    // Auckland moves to NZDT (+13) at 14:00 UTC on 26 September 2026: starts move to 20:00 UTC.
    let rule = WindowRule::RecurringInterval {
        first_start_at: at("2026-09-24T21:00:00Z"),
        every_days: 1,
        duration_minutes: 60,
    };
    assert_eq!(
        states(
            &rule,
            AUCKLAND,
            &[
                "2026-09-26T20:30:00Z",
                "2026-09-26T21:30:00Z",
                "2026-09-27T20:30:00Z",
                "2026-09-27T21:30:00Z",
            ]
        ),
        [true, false, true, false]
    );
}

#[test]
fn mw_001_an_interval_window_starts_at_the_instant_given_even_when_that_local_time_repeats() {
    // 01:30 on 1 November 2026 happens twice in New York; the operator gave the second one.
    let rule = WindowRule::RecurringInterval {
        first_start_at: at("2026-11-01T06:30:00Z"),
        every_days: 1,
        duration_minutes: 60,
    };
    assert_eq!(
        states(
            &rule,
            NEW_YORK,
            &[
                "2026-11-01T05:45:00Z",
                "2026-11-01T06:45:00Z",
                "2026-11-02T06:45:00Z"
            ]
        ),
        [false, true, true]
    );
}

#[test]
fn mw_002_a_window_past_midnight_belongs_to_the_day_it_started_on() {
    let rule = weekly(&[Weekday::Fri], "23:00", 120);
    assert_eq!(
        states(
            &rule,
            UTC,
            &[
                "2026-11-06T22:59:59Z",
                "2026-11-06T23:00:00Z",
                "2026-11-07T00:30:00Z",
                "2026-11-07T00:59:59Z",
                "2026-11-07T01:00:00Z",
                "2026-11-07T23:30:00Z",
            ]
        ),
        [false, true, true, true, false, false]
    );
}

#[test]
fn mw_002_a_seven_day_window_that_started_seven_days_ago_is_still_found() {
    let week = weekly(&[Weekday::Tue], "23:59", 10_080);
    let almost_week = weekly(&[Weekday::Tue], "23:59", 10_079);
    assert!(is_active(&week, UTC, at("2026-11-10T23:58:00Z")));
    assert!(is_active(&almost_week, UTC, at("2026-11-10T23:57:00Z")));
    assert!(!is_active(&almost_week, UTC, at("2026-11-10T23:58:00Z")));
}
