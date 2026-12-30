use super::{DAY, made_today, outdated};
use crate::record::{Point, PointKind};
use uuid::Uuid;

// Monday 5 January 2026, 02:30 UTC.
const MONDAY: u64 = 1_767_580_200;

fn point(day: u64, kind: PointKind) -> Point {
    Point {
        id: Uuid::now_v7(),
        created_at: Some(MONDAY + day * DAY),
        kind,
        complete: true,
    }
}

fn kept_days(points: &[Point]) -> Vec<u64> {
    let gone = outdated(points);
    let kept = points.iter().filter(|point| !gone.contains(&point.id));
    kept.map(|point| (point.created_at.unwrap() - MONDAY) / DAY)
        .collect()
}

#[test]
fn seven_days_and_four_weeks_stay() {
    let points: Vec<_> = (0..60).map(|day| point(day, PointKind::Daily)).collect();
    // Day 59 is a Thursday. The weeks before it end on the Sundays 55, 48 and 41.
    assert_eq!(kept_days(&points), [41, 48, 53, 54, 55, 56, 57, 58, 59]);
}

#[test]
fn a_point_that_a_person_made_is_never_outdated() {
    let mut points = vec![point(0, PointKind::Manual)];
    points.extend((100..140).map(|day| point(day, PointKind::Daily)));
    assert!(kept_days(&points).contains(&0));
}

#[test]
fn a_long_pause_removes_nothing() {
    let points = [point(0, PointKind::Daily), point(400, PointKind::Daily)];
    assert_eq!(outdated(&points), [] as [Uuid; 0]);
}

#[test]
fn only_a_daily_point_counts_as_the_point_of_today() {
    let now = MONDAY + 60;
    assert!(!made_today(&[point(0, PointKind::Manual)], now));
    assert!(made_today(&[point(0, PointKind::Daily)], now));
    assert!(!made_today(&[point(0, PointKind::Daily)], now + DAY));
}
