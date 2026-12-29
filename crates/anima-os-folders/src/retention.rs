//! Which daily restore points stay: 7 days and 4 weeks. Points that a person made always stay.
use crate::record::{Point, PointKind};
use std::collections::BTreeMap;
use uuid::Uuid;

const DAY: u64 = 86_400;
const DAILY: usize = 7;
const WEEKLY: usize = 4;

/// Days and weeks (from Monday) in UTC, so that a change of time zone never drops a point.
pub fn day(seconds: u64) -> u64 {
    seconds / DAY
}

fn week(seconds: u64) -> u64 {
    // 1 January 1970 was a Thursday.
    (day(seconds) + 3) / 7
}

pub fn made_today(points: &[Point], now: u64) -> bool {
    let mut days = daily(points).map(|(_, created_at)| day(created_at));
    days.any(|made| made == day(now))
}

/// The daily points that no rule keeps. The rules count the points that exist, not the days that
/// passed, so a server that was off for a month loses nothing when it starts.
pub fn outdated(points: &[Point]) -> Vec<Uuid> {
    let newest = |period: fn(u64) -> u64, count: usize| {
        let mut latest = BTreeMap::new();
        for (id, created_at) in daily(points) {
            let kept = latest.entry(period(created_at)).or_insert((created_at, id));
            *kept = (*kept).max((created_at, id));
        }
        let recent = latest.into_values().rev().take(count);
        recent.map(|(_, id)| id).collect::<Vec<_>>()
    };
    let (days, weeks) = (newest(day, DAILY), newest(week, WEEKLY));
    let gone = daily(points).filter(|(id, _)| !days.contains(id) && !weeks.contains(id));
    gone.map(|(id, _)| id).collect()
}

fn daily(points: &[Point]) -> impl Iterator<Item = (Uuid, u64)> {
    let daily = points.iter().filter(|point| point.kind == PointKind::Daily);
    daily.filter_map(|point| Some((point.id, point.created_at?)))
}

#[cfg(test)]
mod tests;
