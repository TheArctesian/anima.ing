use chrono::Days;

use super::{Error, Periods, Subject, bounds::checked};

fn rows(days: [i32; 4]) -> Vec<(String, i32)> {
    Subject::ALL
        .into_iter()
        .zip(days)
        .map(|(subject, days)| (subject.as_str().to_owned(), days))
        .collect()
}

#[test]
fn hub_005_a_refused_period_names_the_days_field_and_not_the_value() {
    let refused = checked(Subject::Events, -7).unwrap_err();
    assert_eq!(refused.field, "days");
    assert!(!refused.message.contains("-7"), "{}", refused.message);
}

#[test]
fn hub_005_periods_turn_the_stored_days_into_a_keep_period_for_each_subject() {
    let periods = Periods::from_rows(&rows([5, 6, 40, 9])).unwrap();
    let keep: Vec<_> = Subject::ALL.into_iter().map(|s| periods.keep(s)).collect();
    let days = [5, 6, 40, 9].map(Days::new);
    assert_eq!(keep, days);
}

#[test]
fn hub_005_a_missing_or_out_of_bounds_stored_period_is_unreadable_not_a_default() {
    let mut missing = rows([30, 30, 90, 30]);
    missing.pop();
    let outside = rows([30, 30, 10, 30]);
    for stored in [missing, outside] {
        assert!(matches!(
            Periods::from_rows(&stored),
            Err(Error::Unreadable)
        ));
    }
}
